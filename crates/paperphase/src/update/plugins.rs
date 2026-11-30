//! Durable plugin registration overlay. The operator's baseline stays read-only.
use super::{
    package,
    store::{Active, Installation, InstalledTarget, Job},
};
use anyhow::{Context, Result, ensure};
use paperphase_core::{ConnectorCatalog, ConnectorDefinition};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const OFFICIAL: &str = "Odd-Orbit-Software/Paperphase";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub definition: ConnectorDefinition,
    /// External guests are offline unless a single fixed HTTPS endpoint was reviewed.
    pub source_url: Option<String>,
}
impl Contract {
    pub fn validate(&self) -> Result<()> {
        ConnectorCatalog {
            schema_version: 1,
            connectors: vec![self.definition.clone()],
        }
        .validate()?;
        if let Some(value) = &self.source_url {
            let url = url::Url::parse(value)?;
            ensure!(
                url.scheme() == "https"
                    && url.host_str().is_some()
                    && url.username().is_empty()
                    && url.password().is_none()
                    && url.fragment().is_none(),
                "plugin needs a fixed HTTPS endpoint"
            );
        }
        Ok(())
    }
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PluginRecord {
    pub installed: bool,
    #[serde(default)]
    pub baseline_binding: bool,
    pub target: InstalledTarget,
    /// None uses the operator's baseline binding or a built-in official binding.
    pub contract: Option<Contract>,
}
impl PluginRecord {
    pub fn validate_package(&self, dir: &Path) -> Result<()> {
        let path = dir.join("plugin.json");
        if let Some(expected) = &self.contract {
            ensure!(
                path.metadata()?.len() <= 128 * 1024,
                "plugin description exceeds limit"
            );
            let actual: Contract = super::store::read(&path)?;
            ensure!(
                serde_json::to_value(expected)? == serde_json::to_value(actual)?,
                "Package permissions or connector definition differ from the approved installation"
            );
        } else {
            ensure!(
                !path.exists(),
                "Package requests a new installation contract; review required"
            );
        }
        Ok(())
    }
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum Change {
    Install { record: Box<PluginRecord> },
    Uninstall,
}
impl Installation {
    pub fn plugin_change(&self, job: &Job) -> Result<Option<Change>> {
        let path = self.job_dir(&job.id)?.join("plugin-change.json");
        if path.try_exists()? {
            Ok(Some(super::store::read(&path)?))
        } else {
            Ok(None)
        }
    }
    pub fn effective(&self, active: &Active) -> Result<Self> {
        let mut config = self.clone();
        for (id, record) in &active.plugins {
            ensure!(
                matches!(&record.target.target,package::Target::Plugin{connector_id,..} if id==connector_id)
                    && id != "application",
                "invalid plugin registration"
            );
            if record.installed {
                config.targets.insert(id.clone(), record.target.clone());
            } else {
                config.targets.remove(id);
            }
        }
        config.validate()?;
        Ok(config)
    }
    pub fn check_plugin_contract(&self, job: &Job, directory: &Path) -> Result<()> {
        let record = match self.plugin_change(job)? {
            Some(Change::Install { record }) => Some(*record),
            _ => self.active()?.plugins.remove(&job.target),
        };
        if let Some(record) = record {
            record.validate_package(directory)
        } else {
            ensure!(
                !directory.join("plugin.json").exists(),
                "package needs a reviewed installation contract"
            );
            Ok(())
        }
    }
    pub fn candidate(&self, job: &Job) -> Result<InstalledTarget> {
        if let Some(Change::Install { record }) = self.plugin_change(job)? {
            return Ok(record.target);
        }
        self.effective(&self.active()?)?
            .targets
            .remove(&job.target)
            .context("unknown installed target")
    }
}
pub fn official_binding(id: &str) -> Option<serde_json::Value> {
    if id == "example.temperature" {
        let demo: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../examples/simulator/temperature-bindings.example.json"
        ))
        .ok()?;
        return demo["bindings"].get(0).cloned();
    }

    let builtin: serde_json::Value =
        serde_json::from_str(include_str!("../../../../plugins/bindings.example.json")).ok()?;
    builtin["bindings"]
        .as_array()?
        .iter()
        .find(|r| r["connector_id"] == id)
        .cloned()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Index {
    pub schema_version: u32,
    pub key_id: String,
    pub public_key: String,
    pub plugins: Vec<Contract>,
}
