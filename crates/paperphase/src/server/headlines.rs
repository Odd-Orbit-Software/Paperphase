//! Combine cached RSS and Atom entries without changing a feed's fetch deadline.
use std::collections::{BTreeMap, BTreeSet};

use chrono::DateTime;
use paperphase_core::{ConnectionConfig, Dataset, Field, FieldKind, Snapshot};
use serde_json::{Value, json};

use super::connections::ConnectionStore;

struct Story<'a> {
    title: &'a str,
    link: &'a str,
    publisher: &'a str,
    published: Option<i64>,
    rank: usize,
    feed: &'a str,
}

fn shorten(text: &str, limit: usize) -> String {
    let mut chars = text.chars();
    let mut clipped: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() {
        clipped.pop();
        clipped.push('…');
    }
    clipped
}

fn combine(feeds: &[&ConnectionConfig], store: &ConnectionStore) -> Vec<Snapshot> {
    let mut stories = Vec::new();
    let mut partial = false;
    let mut success = u64::MAX;
    let mut observed = u64::MAX;
    let mut expires = u64::MAX;
    for feed in feeds {
        let data = store.data.get(&feed.id);
        let Some(snapshot) = data
            .and_then(|d| d.snapshot.as_ref())
            .filter(|s| s.dataset.id == "headlines")
        else {
            partial = true;
            continue;
        };
        partial |= snapshot.last_error.is_some() || data.is_some_and(|d| d.last_error.is_some());
        success = success.min(snapshot.last_success_at);
        let effective = snapshot
            .observed_at
            .unwrap_or(snapshot.last_success_at)
            .min(snapshot.last_success_at);
        observed = observed.min(effective);
        expires = expires.min(effective.saturating_add(snapshot.stale_after_secs));
        for (rank, row) in snapshot.dataset.rows.iter().enumerate() {
            let text = |key| row.get(key).and_then(Value::as_str).unwrap_or("").trim();
            let title = text("title");
            if title.is_empty() {
                continue;
            }
            let date = text("published");
            let published = DateTime::parse_from_rfc3339(date)
                .or_else(|_| DateTime::parse_from_rfc2822(date))
                .ok()
                .map(|d| d.timestamp());
            let publisher = text("feed-title");
            stories.push(Story {
                title,
                link: text("link"),
                publisher: if publisher.is_empty() {
                    &feed.label
                } else {
                    publisher
                },
                published,
                rank,
                feed: &feed.id,
            });
        }
    }
    stories.sort_by(|a, b| {
        b.published
            .cmp(&a.published)
            .then(a.rank.cmp(&b.rank))
            .then(a.feed.cmp(b.feed))
    });
    let mut seen = BTreeSet::new();
    let mut lines = Vec::new();
    for story in stories {
        let title = story.title.split_whitespace().collect::<Vec<_>>().join(" ");
        let identity = if story.link.is_empty() {
            format!("title:{}", title.to_lowercase())
        } else {
            format!(
                "link:{}",
                story.link.split('#').next().unwrap_or(story.link)
            )
        };
        if !seen.insert(identity) {
            continue;
        }
        let publisher = story
            .publisher
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        lines.push(format!(
            "{} · {}",
            shorten(&publisher, 48),
            shorten(&title, 147)
        ));
        if lines.len() == 5 {
            break;
        }
    }
    feeds
        .iter()
        .map(|feed| {
            let limit = feed
                .settings
                .get("max_items")
                .and_then(Value::as_u64)
                .unwrap_or(3)
                .clamp(1, 5) as usize;
            let mut summary = lines
                .iter()
                .take(limit)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n");
            if summary.is_empty() && !partial {
                summary = "No headlines".into();
            }
            if partial {
                summary = format!("Some feeds unavailable\n{summary}")
                    .trim_end()
                    .to_owned();
            }
            Snapshot {
                connection_id: feed.id.clone(),
                dataset: Dataset {
                    schema_version: 1,
                    id: "combined-headlines".into(),
                    fields: vec![Field {
                        id: "summary".into(),
                        kind: FieldKind::Text,
                        unit: None,
                    }],
                    rows: vec![BTreeMap::from([("summary".into(), json!(summary))])],
                },
                last_success_at: if success == u64::MAX { 0 } else { success },
                observed_at: (observed != u64::MAX).then_some(observed),
                stale_after_secs: expires.saturating_sub(observed).max(1),
                last_error: partial.then(|| "One or more headline feeds are unavailable".into()),
            }
        })
        .collect()
}

pub(super) fn snapshots(store: &ConnectionStore) -> Vec<Snapshot> {
    let mut groups = BTreeMap::<&str, Vec<&ConnectionConfig>>::new();
    for feed in store
        .connections
        .iter()
        .filter(|c| c.enabled && c.connector_id == "rss.headlines")
    {
        let group = feed
            .settings
            .get("headline_group")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if !group.is_empty() {
            groups.entry(group).or_default().push(feed);
        }
    }
    groups
        .values()
        .flat_map(|group| combine(group, store))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::fetching::ConnectionData;

    #[test]
    fn combines_selected_sources_by_date_and_preserves_partial_and_empty_results() {
        let mut store = ConnectionStore::default();
        for (id, group, title, date) in [
            ("alpha", "Home", "First", "Mon, 30 Nov 2026 10:00:00 GMT"),
            ("beta", "Home", "Latest", "2026-11-30T12:00:00Z"),
            ("gamma", "Elsewhere", "Private", "2026-11-30T13:00:00Z"),
        ] {
            let feed: ConnectionConfig = serde_json::from_value(json!({"id":id,"label":id,"connector_id":"rss.headlines","enabled":true,"poll_interval_secs":1800,"settings":{"headline_group":group}})).unwrap();
            store.connections.push(feed);
            let snapshot: Snapshot = serde_json::from_value(json!({"connection_id":id,"last_success_at":100,"stale_after_secs":900,"dataset":{"schema_version":1,"id":"headlines","fields":[],"rows":[{"title":title,"published":date},{"title":"Undated","link":"https://example.org/shared"}]}})).unwrap();
            store.data.insert(
                id.into(),
                ConnectionData {
                    snapshot: Some(snapshot),
                    ..Default::default()
                },
            );
        }
        let output = |s: &ConnectionStore| {
            snapshots(s)
                .into_iter()
                .find(|r| r.connection_id == "alpha")
                .unwrap()
        };
        let data = output(&store);
        data.dataset.validate().unwrap();
        assert_eq!(
            data.dataset.rows[0]["summary"],
            "beta · Latest\nalpha · First\nalpha · Undated"
        );
        assert!(!data.is_stale(999));
        assert!(data.is_stale(1000));
        store.data.remove("beta");
        assert!(output(&store).last_error.is_some());
        store.connections[1].enabled = false;
        store
            .data
            .get_mut("alpha")
            .unwrap()
            .snapshot
            .as_mut()
            .unwrap()
            .dataset
            .rows
            .clear();
        let empty = output(&store);
        assert!(empty.last_error.is_none());
        assert_eq!(empty.dataset.rows[0]["summary"], "No headlines");
    }
}
