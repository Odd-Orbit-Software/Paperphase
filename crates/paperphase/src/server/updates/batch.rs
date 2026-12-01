//! A batch pins its choices at confirmation. Each ordinary supervisor job owns
//! a copy of the remaining plan so an old supervisor can activate it unchanged.
use super::*;
use anyhow::bail;
use paperphase::update::{package::Target, releases::Release, store::Active};
use semver::Version;
use serde::Serialize;

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Item {
    target: String,
    tag: String,
}

#[derive(Clone, Deserialize, Serialize)]
struct Batch {
    experimental: bool,
    items: Vec<Item>,
    index: usize,
    error: Option<String>,
}

impl Batch {
    fn load(config: &Installation, job: &Job) -> Result<Option<Self>> {
        let path = config.job_dir(&job.id)?.join("batch.json");
        if !path.try_exists()? {
            return Ok(None);
        }
        let batch: Self = store::read(&path)?;
        ensure!(
            batch
                .items
                .get(batch.index)
                .is_some_and(|item| item.target == job.target),
            "Invalid update batch"
        );
        Ok(Some(batch))
    }

    fn has_next(&self) -> bool {
        self.error.is_none() && self.index + 1 < self.items.len()
    }
}

pub(super) fn summary(config: &Installation, job: &Job) -> Result<Option<Value>> {
    Ok(Batch::load(config, job)?.map(|batch| json!({
        "number":batch.index+1, "total":batch.items.len(), "target":config.targets[&job.target].label,
        "error":batch.error, "continuing":job.phase==Phase::Healthy && batch.has_next()
    })))
}

pub(super) fn ensure_available(config: &Installation) -> Result<()> {
    if let Some(job) = config.job()? {
        ensure!(
            job.phase.terminal() && job.phase != Phase::RecoveryRequired,
            "Another update is running or needs recovery."
        );
        if job.phase == Phase::Healthy {
            ensure!(
                !Batch::load(config, &job)?.is_some_and(|b| b.has_next()),
                "Update all is still running."
            );
        }
    }
    Ok(())
}

pub(super) fn latest<'a>(
    list: &'a [Release],
    target: &Target,
    installed: Option<&package::Manifest>,
) -> Option<&'a Release> {
    let first = list.first()?;
    // For opaque third-party tags, GitHub's release ordering is authoritative.
    let candidate = if releases::tag_version(&first.tag, target).is_some() {
        list.iter()
            .filter_map(|r| Some((releases::tag_version(&r.tag, target)?, r)))
            .max_by(|a, b| a.0.cmp_precedence(&b.0))?
            .1
    } else {
        first
    };
    if let Some(old) = installed {
        if old.release == candidate.tag {
            return None;
        }
        if let (Some(old), Some(new)) = (
            releases::tag_version(&old.release, target)
                .or_else(|| Version::parse(&old.version).ok()),
            releases::tag_version(&candidate.tag, target),
        ) && !new.cmp_precedence(&old).is_gt()
        {
            return None;
        }
        // An installed private/experimental tag missing from this channel has
        // no reliable ordering relative to an opaque tag. Leave it for review.
        if releases::tag_version(&candidate.tag, target).is_none()
            && !list.iter().any(|r| r.tag == old.release)
        {
            return None;
        }
    }
    Some(candidate)
}

fn plan(
    config: &Installation,
    active: &Active,
    releases: releases::Discovery,
) -> Result<Vec<Item>> {
    if let Some((id, message)) = releases.errors.into_iter().next() {
        bail!("Could not check {}: {message}", config.targets[&id].label);
    }
    let mut items = Vec::new();
    let mut downloads = 0u64;
    for (id, target) in &config.targets {
        let list = releases
            .targets
            .get(id)
            .context("Missing release check result")?;
        if let Some(candidate) = latest(
            list,
            &target.target,
            active.slots.get(id).map(|s| &s.manifest),
        ) {
            ensure!(
                !target.trusted_keys.is_empty(),
                "A trusted publisher is needed for {}.",
                target.label
            );
            downloads += candidate.asset.bytes;
            items.push(Item {
                target: id.clone(),
                tag: candidate.tag.clone(),
            });
        }
    }
    if !items.is_empty() {
        paperphase::update::storage::check_batch(config, downloads, items.len())?;
    }
    // Even an application using an older update protocol can take the last slot.
    items.sort_by_key(|item| item.target == "application");
    Ok(items)
}

fn start_item(app: Shared, service: Arc<Service>, batch: &Batch) -> Result<Job> {
    let item = &batch.items[batch.index];
    let job = service.config.start_job_with(&item.target, |dir| {
        store::persist(&dir.join("batch.json"), batch)
    })?;
    tokio::spawn(finish(
        app,
        service,
        job.clone(),
        Some((item.tag.clone(), batch.experimental)),
        None,
    ));
    Ok(job)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::server) struct Options {
    #[serde(default)]
    experimental: bool,
}

pub(in crate::server) async fn install_all(
    State(app): State<Shared>,
    Json(options): Json<Options>,
) -> ApiResult<Json<Value>> {
    let service = service(&app)?;
    let _start = service
        .start
        .try_lock()
        .map_err(|_| invalid("Another update is being prepared."))?;
    ensure_available(&service.config).map_err(invalid)?;
    let config = service.config.clone();
    let items = tokio::task::spawn_blocking(move || {
        let releases = releases::check_many(&config.targets, options.experimental)?;
        plan(&config, &config.active()?, releases)
    })
    .await
    .map_err(internal)?
    .map_err(invalid)?;
    if items.is_empty() {
        return Ok(Json(json!({"count":0,"job":null})));
    }
    let batch = Batch {
        index: 0,
        items,
        experimental: options.experimental,
        error: None,
    };
    let job = start_item(app, Arc::clone(&service), &batch).map_err(invalid)?;
    Ok(Json(
        json!({"count":batch.items.len(),"job":public_job(job)}),
    ))
}

// Called once by each new app process. The supervisor marks the preceding
// transaction healthy only after this process starts serving its health route.
pub(in crate::server) fn resume_batch(app: Shared) -> Result<Option<tokio::task::JoinHandle<()>>> {
    let Some(service) = app.updates.as_ref() else {
        return Ok(None);
    };
    let Some(initial) = service.config.job()? else {
        return Ok(None);
    };
    Ok(Some(tokio::spawn(async move {
        if let Err(error) = resume(app, initial).await {
            eprintln!("Could not resume update batch: {error:#}");
        }
    })))
}

async fn resume(app: Shared, initial: Job) -> Result<()> {
    let Some(service) = app.updates.as_ref() else {
        return Ok(());
    };
    let Some(mut batch) = Batch::load(&service.config, &initial)? else {
        return Ok(());
    };
    loop {
        {
            let _guard = service.start.lock().await;
            let Some(mut job) = service.config.job()? else {
                return Ok(());
            };
            if job.id != initial.id || app.stopping.load(std::sync::atomic::Ordering::SeqCst) {
                return Ok(());
            }
            match job.phase {
                Phase::Starting | Phase::RollingBack => {}
                Phase::Healthy if batch.has_next() => {
                    let mut next = batch.clone();
                    next.index += 1;
                    if let Err(error) = start_item(Arc::clone(&app), Arc::clone(service), &next) {
                        batch.error = Some(format!("Could not start the next update: {error}"));
                        store::persist(
                            &service.config.job_dir(&job.id)?.join("batch.json"),
                            &batch,
                        )?;
                    }
                    return Ok(());
                }
                Phase::Downloading | Phase::Verifying | Phase::WaitingForDisplay => {
                    job.phase = Phase::Failed;
                    job.message = "Update all stopped because preparation was interrupted.".into();
                    service.config.save_job(&job)?;
                    return Ok(());
                }
                _ => return Ok(()),
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use paperphase::update::{
        releases::Asset,
        store::{InstalledTarget, Slot},
    };
    use std::{collections::BTreeMap, path::PathBuf};

    fn release(tag: &str) -> Release {
        Release {
            tag: tag.into(),
            name: tag.into(),
            notes: String::new(),
            url: String::new(),
            prerelease: false,
            published_at: None,
            asset: Asset {
                name: "test.ppkg".into(),
                bytes: 1,
                digest: None,
            },
        }
    }
    #[test]
    fn release_choices_sort_by_semver_for_hosts_and_plugins() {
        let host = Target::Application {
            platform: "aarch64-unknown-linux-gnu".into(),
        };
        let plugin = Target::Plugin {
            connector_id: "qr.code".into(),
            abi: package::PLUGIN_ABI.into(),
        };
        for (target, input, expected) in [
            (
                host,
                vec![
                    "v0.1.0-foundation.9",
                    "v0.1.0-foundation.11",
                    "v0.1.0-foundation.2",
                    "v0.1.0",
                    "v0.1.0-foundation.10",
                ],
                vec![
                    "v0.1.0",
                    "v0.1.0-foundation.11",
                    "v0.1.0-foundation.10",
                    "v0.1.0-foundation.9",
                    "v0.1.0-foundation.2",
                ],
            ),
            (
                plugin,
                vec![
                    "nightly",
                    "plugin-qr.code-v1.2.0",
                    "1.10.0+z",
                    "plugin-qr.code-v1.10.0+a",
                    "snapshot",
                    "plugin-qr.code-v1.10.0-rc.2",
                ],
                vec![
                    "1.10.0+z",
                    "plugin-qr.code-v1.10.0+a",
                    "plugin-qr.code-v1.10.0-rc.2",
                    "plugin-qr.code-v1.2.0",
                    "nightly",
                    "snapshot",
                ],
            ),
        ] {
            let mut list: Vec<_> = input.into_iter().map(release).collect();
            releases::sort_for_display(&mut list, &target);
            assert_eq!(
                list.iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(),
                expected
            );
        }
    }

    #[test]
    fn batch_pins_newest_skips_installed_and_continues_only_after_health() {
        let temp = tempfile::tempdir().unwrap();
        let host = Target::Application {
            platform: agent::platform(),
        };
        let plugin = |id: &str| Target::Plugin {
            connector_id: id.into(),
            abi: package::PLUGIN_ABI.into(),
        };
        let items = [
            ("application", host),
            ("rss.headlines", plugin("rss.headlines")),
            ("daily.quote", plugin("daily.quote")),
        ];
        let trusted = BTreeMap::from([(
            "test".into(),
            "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=".into(),
        )]);
        let config = Installation {
            schema_version: 1,
            root: temp.path().join("install"),
            data_dir: temp.path().join("data"),
            working_dir: None,
            health_url: "http://127.0.0.1:8080/api/update-health".into(),
            status_port: 8082,
            app_args: vec!["serve".into()],
            targets: items
                .into_iter()
                .map(|(id, target)| {
                    (
                        id.into(),
                        InstalledTarget {
                            label: id.into(),
                            repository: "test/repo".into(),
                            trusted_keys: trusted.clone(),
                            target,
                            baseline: temp.path().join(id),
                        },
                    )
                })
                .collect(),
        };
        std::fs::create_dir(&config.data_dir).unwrap();
        config.init().unwrap();
        let mut active = Active::default();
        active.slots.insert(
            "daily.quote".into(),
            Slot {
                directory: PathBuf::new(),
                manifest: package::Manifest {
                    schema_version: 1,
                    state_schema: 1,
                    update_protocol: 1,
                    repository: "test/repo".into(),
                    release: "plugin-daily.quote-v0.2.0".into(),
                    version: "0.2.0".into(),
                    build: "newer".into(),
                    target: plugin("daily.quote"),
                    files: vec![],
                },
            },
        );
        let found = releases::Discovery {
            targets: BTreeMap::from([
                (
                    "application".into(),
                    vec![
                        release("v0.1.0-foundation.9"),
                        release("v0.1.0-foundation.10"),
                    ],
                ),
                (
                    "rss.headlines".into(),
                    vec![release("plugin-rss.headlines-v0.1.1")],
                ),
                ("daily.quote".into(), vec![release("v0.1.0-foundation.3")]),
            ]),
            errors: Default::default(),
        };
        let items = plan(&config, &active, found).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].target, "rss.headlines");
        assert_eq!(items[1].tag, "v0.1.0-foundation.10");
        let batch = Batch {
            items,
            index: 0,
            error: None,
            experimental: true,
        };
        let mut job = config
            .start_job_with("rss.headlines", |dir| {
                store::persist(&dir.join("batch.json"), &batch)
            })
            .unwrap();
        assert!(
            !summary(&config, &job).unwrap().unwrap()["continuing"]
                .as_bool()
                .unwrap()
        );
        job.phase = Phase::Healthy;
        config.save_job(&job).unwrap();
        assert!(ensure_available(&config).is_err());
        assert_eq!(summary(&config, &job).unwrap().unwrap()["continuing"], true);
        job.phase = Phase::RolledBack;
        config.save_job(&job).unwrap();
        assert!(ensure_available(&config).is_ok());
    }
}
