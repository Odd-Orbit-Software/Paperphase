//! Discovery is read-only. Only the reviewed, signed package can supply executable code.
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use paperphase::update::{
    plugins::{Change, OFFICIAL, PluginRecord, official_binding},
    store::InstalledTarget,
};
use paperphase_core::ConnectorCatalog;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub(in crate::server) struct Browse {
    repository: String,
    #[serde(default)]
    experimental: bool,
}
#[derive(Clone)]
pub(super) struct Offer {
    record: PluginRecord,
    tag: String,
    fingerprint: String,
    experimental: bool,
}
fn supported() -> bool {
    std::env::var("PAPERPHASE_PLUGIN_PROTOCOL").as_deref() == Ok("1")
}
pub(in crate::server) async fn inventory(State(app): State<Shared>) -> ApiResult<Json<Value>> {
    let Some(service) = &app.updates else {
        return Ok(Json(
            json!({"managed":false,"supported":false,"plugins":[]}),
        ));
    };
    let active = service.config.active().map_err(internal)?;
    let connections = app.connections.lock().await.connections.clone();
    let saved_designs = app.designs.lock().await.designs.clone();
    let ws = app.workspace.lock().await;
    let mut list = Vec::new();
    for (id, target) in &service.config.targets {
        if id == "application" {
            continue;
        }
        let sources: BTreeMap<_, _> = connections
            .iter()
            .filter(|c| &c.connector_id == id)
            .map(|c| (&c.id, &c.label))
            .collect();
        let mut components = Vec::new();
        for area in &ws.saved.layout.components {
            for c in std::iter::once(area).chain(area.rotation.iter().flat_map(|r| &r.members)) {
                if c.blocks.iter().any(|b| {
                    b.source
                        .binding()
                        .is_some_and(|b| sources.contains_key(&b.connection_id))
                }) {
                    components.push(c.label.as_ref().unwrap_or(&c.id));
                }
            }
        }
        let designs: Vec<_> = saved_designs
            .iter()
            .filter(|d| &d.connector_id == id)
            .map(|d| &d.name)
            .collect();
        list.push(json!({"id":id,"name":target.label,"repository":target.repository,"installed":true,"version":active.slots.get(id).map(|s|&s.manifest.version),"sources":sources.values().collect::<Vec<_>>(),"components":components,"designs":designs}));
    }
    for (id, record) in active.plugins.iter().filter(|(_, r)| !r.installed) {
        list.push(json!({"id":id,"name":record.target.label,"repository":record.target.repository,"installed":false,"sources":[],"components":[],"designs":[]}));
    }
    Ok(Json(
        json!({"managed":true,"supported":supported(),"plugins":list}),
    ))
}
fn discover(
    config: &Installation,
    definitions: &ConnectorCatalog,
    request: Browse,
) -> Result<(Vec<Value>, BTreeMap<String, Offer>)> {
    let repo = request
        .repository
        .trim()
        .trim_end_matches('/')
        .trim_start_matches("https://github.com/");
    ensure!(
        package::repository_valid(repo),
        "Enter a public GitHub owner/repository or repository URL."
    );
    let official = repo.eq_ignore_ascii_case(OFFICIAL);
    let repo = if official { OFFICIAL } else { repo };
    let active = config.active()?;
    let mut records = BTreeMap::new();
    let mut keyset = package::PublicKeys::new();
    let mut access = BTreeMap::new();
    if official {
        keyset = serde_json::from_value(
            serde_json::from_str::<Value>(include_str!(
                "../../../../../deploy/publisher-keys.json"
            ))?["trusted_keys"]
                .clone(),
        )?;
        for d in &definitions.connectors {
            let Some(b) = official_binding(&d.id) else {
                continue;
            };
            let mut grants = Vec::new();
            if b["offline"] == true {
                grants.push("Works offline".to_owned());
            }
            if let Some(url) = b["source_url"].as_str() {
                grants.push(format!("Network: {url}"));
            }
            if let Some(field) = b["source_setting"].as_str() {
                grants.push(format!("Network: address supplied in {field}"));
            }
            if let Some(headers) = b["request_headers"].as_object() {
                grants.push(format!(
                    "Credential fields: {}",
                    headers
                        .values()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            if d.id == "calendar.google" {
                grants.push("Uses the selected Google account".into());
            }
            if let Some(url) = b["reference_archive"]["url"].as_str() {
                grants.push(format!("Reference download: {url}"));
            }
            records.insert(d.id.clone(), (d.clone(), None));
            access.insert(d.id.clone(), grants.join(" · "));
        }
    }
    let index = releases::plugin_index(repo)?;
    ensure!(
        official
            || index.is_some()
            || active
                .plugins
                .values()
                .any(|r| !r.installed && r.baseline_binding && r.target.repository == repo),
        "No paperphase-plugins.json catalog was found in that repository."
    );
    if let Some(index) = index {
        ensure!(
            index.schema_version == 1
                && index.plugins.len() <= 32
                && store::identifier(&index.key_id)
                && STANDARD.decode(&index.public_key)?.len() == 32,
            "Invalid plugin catalog or publisher key"
        );
        if official {
            ensure!(
                keyset.get(&index.key_id) == Some(&index.public_key),
                "Official catalog publisher differs from the built-in key"
            );
        } else {
            keyset = BTreeMap::from([(index.key_id, index.public_key)]);
        }

        for contract in index.plugins {
            contract.validate()?;
            let id = contract.definition.id.clone();
            ensure!(
                id != "application" && !records.contains_key(&id),
                "duplicate or reserved plugin ID"
            );
            // Built-in and operator definitions reserve their IDs even before first install.
            if (official_binding(&id).is_some() || definitions.get(&id).is_some())
                && !active
                    .plugins
                    .get(&id)
                    .is_some_and(|r| r.target.repository == repo && r.contract.is_some())
            {
                continue;
            }
            let mut permissions = contract
                .source_url
                .as_ref()
                .map(|u| format!("Network: {u}"))
                .unwrap_or_else(|| "Works offline".into());
            let secrets = contract
                .definition
                .settings
                .iter()
                .filter(|s| s.input.is_secret())
                .map(|s| s.label.as_str())
                .collect::<Vec<_>>();
            if !secrets.is_empty() {
                permissions.push_str(&format!(" · Source credentials: {}", secrets.join(", ")));
            }
            access.insert(id.clone(), permissions);
            records.insert(id, (contract.definition.clone(), Some(contract)));
        }
    }
    let mut targets = BTreeMap::new();
    for (id, (d, _)) in &records {
        targets.insert(
            id.clone(),
            InstalledTarget {
                label: d.name.clone(),
                repository: repo.into(),
                trusted_keys: keyset.clone(),
                target: package::Target::Plugin {
                    connector_id: id.clone(),
                    abi: package::PLUGIN_ABI.into(),
                },
                baseline: config
                    .root
                    .join("slots")
                    .join("requires-installation")
                    .join("plugin.wasm"),
            },
        );
    }
    // A baseline's original grants and publisher stay pinned across removal.
    for (id, r) in &active.plugins {
        if !r.installed
            && r.target.repository == repo
            && r.baseline_binding
            && let Some(d) = definitions.get(id)
        {
            targets.insert(id.clone(), r.target.clone());
            records.insert(id.clone(), (d.clone(), None));
            access.insert(
                id.clone(),
                "Existing host-configured connector permissions".into(),
            );
        }
    }
    let mut matches = releases::check_many(&targets, request.experimental)?;
    if !targets.is_empty()
        && matches.errors.len() == targets.len()
        && let Some(error) = matches.errors.values().next()
    {
        anyhow::bail!("{error}");
    }
    let mut offers = BTreeMap::new();
    let mut result = Vec::new();
    for (id, (d, contract)) in records {
        let target = targets.remove(&id).unwrap();
        let installed = config.targets.contains_key(&id);
        if active.plugins.get(&id).is_some_and(|r| {
            r.target.repository != target.repository
                || r.target.trusted_keys != target.trusted_keys
                || match (&r.contract, &contract) {
                    // Stored secrets must retain their original types when reinstalling.
                    (Some(old), Some(new)) => {
                        serde_json::to_value(&old.definition.settings).ok()
                            != serde_json::to_value(&new.definition.settings).ok()
                    }
                    (None, None) => false,
                    _ => true,
                }
        }) {
            continue;
        }
        let release = matches
            .targets
            .remove(&id)
            .and_then(|v| batch::latest(&v, &target.target, None).cloned());
        let fingerprint = target
            .trusted_keys
            .values()
            .next()
            .map(|k| STANDARD.decode(k).map(|v| package::sha256(&v)))
            .transpose()?
            .unwrap_or_default();
        let record = PluginRecord {
            baseline_binding: active.plugins.get(&id).is_some_and(|r| r.baseline_binding),
            installed: true,
            target,
            contract,
        };
        let review = package::sha256(&serde_json::to_vec(&(
            &record,
            &release,
            request.experimental,
        ))?);
        if !installed && let Some(r) = &release {
            offers.insert(
                review.clone(),
                Offer {
                    record,
                    tag: r.tag.clone(),
                    fingerprint: fingerprint.clone(),
                    experimental: request.experimental,
                },
            );
        }
        result.push(json!({"id":id,"name":d.name,"description":d.description,"repository":repo,"access":access[&id],"installed":installed,"lookup_error":matches.errors.get(&id),"tag":release.as_ref().map(|r|&r.tag),"review":review,"fingerprint":fingerprint,"official":official}));
    }
    Ok((result, offers))
}
pub(in crate::server) async fn catalog(
    State(app): State<Shared>,
    Json(request): Json<Browse>,
) -> ApiResult<Json<Value>> {
    let service = service(&app)?;
    let config = service.config.clone();
    let definitions = app.connector_catalog.clone();
    let (rows, offers) =
        tokio::task::spawn_blocking(move || discover(&config, &definitions, request))
            .await
            .map_err(internal)?
            .map_err(invalid)?;
    let mut cache = service.offers.lock().await;
    if cache.len() + offers.len() > 128 {
        cache.clear();
    }
    cache.extend(offers);
    Ok(Json(json!({"plugins":rows})))
}
#[derive(Deserialize)]
pub(in crate::server) struct InstallOffer {
    review: String,
    #[serde(default)]
    fingerprint: String,
}
pub(in crate::server) async fn install(
    State(app): State<Shared>,
    Json(req): Json<InstallOffer>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let svc = service(&app)?;
    let offer = svc
        .offers
        .lock()
        .await
        .get(&req.review)
        .cloned()
        .ok_or_else(|| invalid("Check the catalog again before installing."))?;
    let target = &offer.record.target;
    if target.repository != OFFICIAL
        && !offer
            .fingerprint
            .eq_ignore_ascii_case(req.fingerprint.trim())
    {
        return Err(invalid("The publisher fingerprint did not match."));
    }
    let package::Target::Plugin {
        connector_id: id, ..
    } = &target.target
    else {
        return Err(invalid("Invalid plugin"));
    };
    if svc.config.targets.contains_key(id) {
        return Err(invalid("Plugin already installed"));
    }
    if app.executors.as_ref().is_some_and(|r| r.supports(id)) {
        return Err(invalid("An operator-managed binding already owns this ID."));
    }
    let id = id.clone();
    start(
        app,
        svc,
        id,
        Change::Install {
            record: Box::new(offer.record),
        },
        Some((offer.tag, offer.experimental)),
    )
    .await
}
#[derive(Deserialize)]
pub(in crate::server) struct Remove {
    target: String,
}
pub(in crate::server) async fn uninstall(
    State(app): State<Shared>,
    Json(req): Json<Remove>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let svc = service(&app)?;
    if !svc
        .config
        .targets
        .get(&req.target)
        .is_some_and(|t| matches!(t.target, package::Target::Plugin { .. }))
    {
        return Err(invalid("Select an installed plugin."));
    }
    start(app, svc, req.target, Change::Uninstall, None).await
}
async fn start(
    app: Shared,
    svc: Arc<Service>,
    id: String,
    change: Change,
    release: Option<(String, bool)>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    if !supported() {
        return Err(invalid(
            "Upgrade the Pi update supervisor to enable plugin changes.",
        ));
    }
    let _guard = svc
        .start
        .try_lock()
        .map_err(|_| invalid("Another update is being prepared."))?;
    batch::ensure_available(&svc.config).map_err(invalid)?;
    let job = svc.config.start_plugin_job(&id, &change).map_err(invalid)?;
    let response = public_job(job.clone());
    tokio::spawn(finish(app, svc.clone(), job, release, None));
    Ok((StatusCode::ACCEPTED, Json(response)))
}
