//! Durable whole-file replacement. Serialization and size limits belong to callers.
use std::{
    fs::File,
    io::{self, Write},
    path::Path,
};

pub fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    replace_with(path, bytes, |parent| File::open(parent)?.sync_all())
}

fn replace_with(
    path: &Path,
    bytes: &[u8],
    sync_parent: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("missing parent directory"))?;
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    temp.persist(path).map_err(|e| e.error)?;
    // The new bytes are already visible. Reporting a rejected transaction here
    // could cause a caller to keep serving the previous in-memory version.
    if let Err(error) = sync_parent(parent) {
        eprintln!(
            "{} committed, but directory sync failed: {error}",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_rename_failure_from_failed_sync_after_commit() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("record");
        std::fs::create_dir(&path).unwrap();
        assert!(replace_with(&path, b"new", |_| panic!("rename failed")).is_err());
        assert!(path.is_dir());
        std::fs::remove_dir(&path).unwrap();
        replace_with(&path, b"new", |_| Err(io::Error::other("sync failed"))).unwrap();
        assert_eq!(std::fs::read(path).unwrap(), b"new");
    }
}
