//! Managed storage estimates and explicit, offline retention.
use super::store::{self, Active, Installation, Job, Phase};
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn tree_bytes(path: &Path) -> Result<u64> {
    let meta = path.symlink_metadata()?;
    if meta.is_file() {
        return Ok(meta.len());
    }
    ensure!(
        meta.is_dir(),
        "unexpected link or special file in {}",
        path.display()
    );
    let mut bytes = 0u64;
    for entry in path.read_dir()? {
        bytes = bytes
            .checked_add(tree_bytes(&entry?.path())?)
            .context("storage size overflow")?;
    }
    Ok(bytes)
}

#[cfg(target_os = "linux")]
pub fn check_batch(config: &Installation, downloads: u64, count: usize) -> Result<()> {
    use std::os::unix::fs::MetadataExt;
    let available = |path: &Path| -> Result<u64> {
        let stat = rustix::fs::statvfs(path)?;
        Ok(stat.f_bavail.saturating_mul(stat.f_frsize))
    };
    let backup = tree_bytes(&config.data_dir)?;
    let same_device = config.root.metadata()?.dev() == config.data_dir.metadata()?.dev();
    let free = available(&config.root)?;
    let restore_free = if same_device {
        free
    } else {
        available(&config.data_dir)?
    };
    check_budget(downloads, count, backup, free, restore_free, same_device)
}

// The managed Pi supervisor runs on Linux. Keep other simulator builds usable.
#[cfg(not(target_os = "linux"))]
pub fn check_batch(_: &Installation, _: u64, _: usize) -> Result<()> {
    Ok(())
}

#[cfg(any(test, target_os = "linux"))]
fn check_budget(
    downloads: u64,
    count: usize,
    backup: u64,
    free: u64,
    restore_free: u64,
    shared: bool,
) -> Result<()> {
    // Compressed download sizes are known before verification. Expanded slots
    // and filesystem overhead can still require additional space.
    let required = downloads
        .saturating_add(backup.saturating_mul(count as u64))
        .saturating_add(if shared { backup } else { 0 });
    ensure!(
        required <= free,
        "Update all needs at least {required} bytes on managed storage. {free} bytes are free. Review old updates with the supervisor prune command."
    );
    ensure!(
        backup <= restore_free,
        "Rollback needs {backup} bytes on private storage. {restore_free} bytes are free."
    );
    Ok(())
}

fn protect(active: &Active, paths: &mut Vec<PathBuf>) {
    paths.extend(active.slots.values().map(|s| s.directory.clone()));
    paths.extend(active.plugins.values().map(|p| p.target.baseline.clone()));
}

/// Keep the current transaction, its rollback point, installed slots and all
/// unsuccessful transactions. Only known artifacts of older healthy jobs qualify.
pub fn prune(config: &Installation, apply: bool) -> Result<Vec<(PathBuf, u64)>> {
    let _lock = store::agent_lock(config)?;
    ensure!(
        !super::agent::child_running(config)?,
        "stop the managed application before cleanup"
    );
    let current = config.job()?.context("no completed update to retain")?;
    ensure!(
        current.phase == Phase::Healthy && current.backup_complete,
        "cleanup needs a healthy current update with a complete rollback backup"
    );
    let previous = current
        .previous
        .as_ref()
        .context("missing rollback record")?;
    let root = config.root.canonicalize()?;
    for subdir in ["jobs", "slots", "backups"] {
        ensure!(
            root.join(subdir).symlink_metadata()?.is_dir(),
            "invalid managed storage folder"
        );
    }
    let backup = root.join("backups").join(&current.id);
    ensure!(
        backup.symlink_metadata()?.is_dir()
            && backup.join("data").symlink_metadata()?.is_dir()
            && store::read::<bool>(&backup.join("complete.json"))?,
        "rollback backup is unavailable"
    );
    let active = config.active()?;
    ensure!(
        previous.generation.checked_add(1) == Some(active.generation),
        "current installation does not match the healthy transaction"
    );
    let mut protected: Vec<_> = config
        .targets
        .values()
        .map(|t| t.baseline.clone())
        .collect();
    protected.push(config.data_dir.clone());
    for state in [&active, previous] {
        let effective = config.effective(state)?;
        for (id, target) in &effective.targets {
            ensure!(
                state.slots.contains_key(id) || target.baseline.is_file(),
                "missing baseline for {id}"
            );
        }
        for (id, slot) in &state.slots {
            effective.check_slot(id, slot)?;
        }
        protect(state, &mut protected);
    }
    let mut candidates = Vec::new();
    for entry in root.join("jobs").read_dir()? {
        let entry = entry?;
        let id = entry.file_name();
        let Some(id) = id.to_str().filter(|s| store::job_id(s)) else {
            continue;
        };
        ensure!(entry.file_type()?.is_dir(), "invalid job folder");
        if id == current.id {
            continue;
        }
        let record = entry.path().join("job.json");
        if !record.try_exists()? {
            continue;
        }
        let job: Job = store::read(&record)?;
        ensure!(
            job.id == id && job.schema_version == 1,
            "invalid archived job"
        );
        if job.phase == Phase::Healthy
            && job.backup_complete
            && job
                .previous
                .as_ref()
                .is_some_and(|p| p.generation < previous.generation)
        {
            candidates.extend([
                entry.path().join("package.ppkg"),
                root.join("slots").join(id),
                root.join("backups").join(id),
            ]);
        } else if let Some(state) = job.previous {
            protect(&state, &mut protected);
        }
    }
    let mut aliases = Vec::new();
    for path in &protected {
        match path.canonicalize() {
            Ok(alias) => aliases.push(alias),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    protected.extend(aliases);
    let mut files = Vec::new();
    for path in candidates {
        if path.try_exists()? && !protected.iter().any(|keep| keep.starts_with(&path)) {
            files.push((path.clone(), tree_bytes(&path)?));
        }
    }
    files.sort();
    if apply {
        for (path, _) in &files {
            if path.symlink_metadata()?.is_dir() {
                fs::remove_dir_all(path)?;
            } else {
                fs::remove_file(path)?;
            }
        }
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn small_disks_cover_downloads_all_backups_and_a_restore_on_the_correct_device() {
        assert!(check_budget(20, 2, 10, 50, 50, true).is_ok());
        assert!(check_budget(20, 2, 10, 49, 49, true).is_err());
        assert!(check_budget(20, 2, 10, 40, 10, false).is_ok());
        assert!(check_budget(20, 2, 10, 40, 9, false).is_err());
    }
}
