//! Whole-display pages share unassigned components and the normal refresh controller.
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{Component, QuietHours, Result, require, valid_id};

/// Reserved preview/runtime selection key, outside the component ID alphabet.
pub const PAGE_SELECTION: &str = "@page";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DisplayPage {
    pub id: String,
    pub name: String,
    pub dwell_secs: u32,
    pub components: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<QuietHours>,
}

impl DisplayPage {
    pub fn eligible(&self, at: u64) -> bool {
        self.window
            .as_ref()
            .is_none_or(|w| w.contains(at).unwrap_or(false))
    }
}

pub(crate) fn validate(pages: &[DisplayPage], components: &[Component]) -> Result<()> {
    require(pages.len() <= 16, "pages", "at most 16 pages are supported")?;
    let mut ids = BTreeSet::new();
    let mut assigned = BTreeSet::new();
    for page in pages {
        require(
            valid_id(&page.id) && ids.insert(&page.id),
            "pages.id",
            "page IDs must be valid and unique",
        )?;
        require(
            !page.name.trim().is_empty() && page.name.len() <= 96,
            "pages.name",
            "page names must be 1–96 bytes",
        )?;
        require(
            (5..=86400).contains(&page.dwell_secs),
            "pages.dwell_secs",
            "page duration must be 5–86400 seconds",
        )?;
        if let Some(window) = &page.window {
            window.validate()?;
        }
        for id in &page.components {
            require(
                components.iter().any(|c| &c.id == id) && assigned.insert(id),
                "pages.components",
                "a page can only own an existing, unassigned component",
            )?;
        }
    }
    Ok(())
}
