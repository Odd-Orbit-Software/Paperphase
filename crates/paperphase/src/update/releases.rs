//! GitHub discovery/downloads never reuse connector authentication or accept arbitrary origins.
use super::{
    package::{self, Target},
    store::InstalledTarget,
};
use anyhow::{Context, Result, bail, ensure};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{Read, Write},
    path::Path,
    time::{Duration, Instant},
};
use url::Url;

#[derive(Clone, Deserialize, Serialize)]
pub struct Release {
    pub tag: String,
    pub name: String,
    pub notes: String,
    pub url: String,
    pub prerelease: bool,
    pub published_at: Option<String>,
    pub asset: Asset,
}
#[derive(Clone, Deserialize, Serialize)]
pub struct Asset {
    pub name: String,
    pub bytes: u64,
    pub digest: Option<String>,
}
#[derive(Clone, Deserialize)]
struct GithubRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    draft: bool,
    prerelease: bool,
    published_at: Option<String>,
    assets: Vec<GithubAsset>,
}
#[derive(Clone, Deserialize)]
struct GithubAsset {
    name: String,
    size: u64,
    digest: Option<String>,
}

pub fn tag_version(tag: &str, target: &Target) -> Option<Version> {
    let value = match target {
        Target::Plugin { connector_id, .. } => tag
            .strip_prefix(&format!("plugin-{connector_id}-v"))
            .or_else(|| tag.strip_prefix('v')),
        Target::Application { .. } => tag.strip_prefix('v'),
    }?;
    Version::parse(value).ok()
}

/// Put versioned choices first. A stable sort retains discovery order for
/// equal precedence (including build metadata) and for unversioned releases.
pub fn sort_for_display(releases: &mut [Release], target: &Target) {
    releases.sort_by_cached_key(|release| {
        let version =
            tag_version(&release.tag, target).or_else(|| Version::parse(&release.tag).ok());
        std::cmp::Reverse(version.map(|v| (v.major, v.minor, v.patch, v.pre)))
    });
}

pub fn asset_name(target: &Target) -> String {
    match target {
        Target::Application { platform } => format!("paperphase-{platform}.ppkg"),
        Target::Plugin { connector_id, .. } => format!("{connector_id}.ppkg"),
    }
}
fn decode_segment(value: &str) -> Result<String> {
    let mut out = Vec::new();
    let mut chars = value.bytes();
    while let Some(c) = chars.next() {
        if c == b'%' {
            let a = chars.next().context("incomplete URL escape")?;
            let b = chars.next().context("incomplete URL escape")?;
            out.push(
                (a as char).to_digit(16).context("invalid URL escape")? as u8 * 16
                    + (b as char).to_digit(16).context("invalid URL escape")? as u8,
            );
        } else {
            out.push(c);
        }
    }
    Ok(String::from_utf8(out)?)
}
pub fn release_tag(value: &str, repository: &str) -> Result<String> {
    let url = Url::parse(value).context("use a full HTTPS GitHub release URL")?;
    ensure!(
        url.scheme() == "https"
            && url.host_str() == Some("github.com")
            && url.port().is_none()
            && url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none(),
        "use a GitHub release URL without credentials, query or fragment"
    );
    let parts: Vec<_> = url
        .path_segments()
        .context("invalid release URL")?
        .collect();
    ensure!(
        parts.len() >= 5 && parts[2] == "releases" && parts[3] == "tag",
        "use a specific GitHub release page"
    );
    ensure!(
        format!("{}/{}", parts[0], parts[1]).eq_ignore_ascii_case(repository),
        "this release belongs to a different configured repository"
    );
    let tag = decode_segment(&parts[4..].join("/"))?;
    validate_tag(&tag)?;
    Ok(tag)
}
fn validate_tag(tag: &str) -> Result<()> {
    ensure!(
        !tag.is_empty() && tag.len() <= 128 && !tag.chars().any(char::is_control),
        "invalid release tag"
    );
    Ok(())
}
fn api_url(repo: &str, tag: Option<&str>) -> Result<Url> {
    ensure!(package::repository_valid(repo), "invalid GitHub repository");
    let mut url = Url::parse(&format!("https://api.github.com/repos/{repo}/releases"))?;
    if let Some(tag) = tag {
        validate_tag(tag)?;
        url.path_segments_mut().unwrap().extend(["tags", tag]);
    } else {
        url.query_pairs_mut()
            .append_pair("per_page", &PAGE_SIZE.to_string());
    }
    Ok(url)
}
fn public_url(repo: &str, tag: &str) -> Result<Url> {
    let mut url = Url::parse(&format!("https://github.com/{repo}/releases/tag/"))?;
    url.path_segments_mut().unwrap().pop_if_empty().push(tag);
    Ok(url)
}
fn bounded_json<T: serde::de::DeserializeOwned>(
    mut response: reqwest::blocking::Response,
) -> Result<T> {
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        bail!("No published release was found in this repository.");
    }
    if response.status() == reqwest::StatusCode::FORBIDDEN
        || response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS
    {
        bail!("GitHub is limiting update checks. Try again later.");
    }
    ensure!(
        response.status().is_success(),
        "GitHub release check failed ({})",
        response.status()
    );
    let mut bytes = Vec::new();
    response
        .by_ref()
        .take(1024 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= 1024 * 1024,
        "GitHub release metadata exceeds limit"
    );
    Ok(serde_json::from_slice(&bytes)?)
}
fn select(
    raw: &GithubRelease,
    target: &InstalledTarget,
    experimental: bool,
) -> Result<Option<Release>> {
    if raw.draft || raw.prerelease && !experimental {
        return Ok(None);
    }
    validate_tag(&raw.tag_name)?;
    let name = asset_name(&target.target);
    let Some(asset) = raw.assets.iter().find(|a| a.name == name) else {
        return Ok(None);
    };
    ensure!(
        asset.size > 0 && asset.size <= package::DOWNLOAD_LIMIT,
        "release package exceeds download limit"
    );
    if let Some(digest) = &asset.digest {
        let value = digest
            .strip_prefix("sha256:")
            .context("unsupported GitHub asset digest")?;
        ensure!(
            value.len() == 64
                && value
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "invalid GitHub asset digest"
        );
    }
    let mut notes = raw.body.clone().unwrap_or_default();
    if notes.len() > 16384 {
        let mut end = 16384;
        while !notes.is_char_boundary(end) {
            end -= 1;
        }
        notes.truncate(end);
    }
    Ok(Some(Release {
        url: public_url(&target.repository, &raw.tag_name)?.into(),
        name: raw
            .name
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| raw.tag_name.clone()),
        tag: raw.tag_name.clone(),
        notes,
        prerelease: raw.prerelease,
        published_at: raw.published_at.clone(),
        asset: Asset {
            name,
            bytes: asset.size,
            digest: asset.digest.clone(),
        },
    }))
}
pub fn check(
    target: &InstalledTarget,
    experimental: bool,
    tag: Option<&str>,
) -> Result<Vec<Release>> {
    let client = paperphase_runtime::shared_http_client(Duration::from_secs(20))
        .map_err(|e| anyhow::anyhow!("{e:#}"))?;
    if let Some(tag) = tag {
        let response = request_release(&client, api_url(&target.repository, Some(tag))?)?;
        let raw: GithubRelease = bounded_json(response)?;
        return Ok(select(&raw, target, experimental)?.into_iter().collect());
    }
    let mut discovery = Discovery::default();
    discover(
        &[("selected", target)],
        experimental,
        &mut discovery,
        |page| release_page(&client, &target.repository, page),
    );
    if let Some(error) = discovery.errors.remove("selected") {
        bail!(error);
    }
    Ok(discovery.targets.remove("selected").unwrap_or_default())
}

fn request_release(
    client: &reqwest::blocking::Client,
    url: Url,
) -> Result<reqwest::blocking::Response> {
    client
        .get(url)
        .header("accept", "application/vnd.github+json")
        .header("x-github-api-version", "2022-11-28")
        .send()
        .context("Could not reach GitHub. Check the connection and try again.")
}

fn download_origin(url: &Url) -> bool {
    url.scheme() == "https"
        && matches!(
            url.host_str(),
            Some(
                "github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
            )
        )
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
}
pub fn download(
    target: &InstalledTarget,
    release: &Release,
    destination: &Path,
    mut progress: impl FnMut(u64, u64) -> Result<()>,
) -> Result<()> {
    let client = paperphase_runtime::shared_http_client(Duration::from_secs(120))
        .map_err(|e| anyhow::anyhow!("{e:#}"))?;
    let mut url = Url::parse(&format!(
        "https://github.com/{}/releases/download/",
        target.repository
    ))?;
    url.path_segments_mut()
        .unwrap()
        .pop_if_empty()
        .extend([release.tag.as_str(), release.asset.name.as_str()]);
    let mut final_response = None;
    for _ in 0..5 {
        ensure!(
            download_origin(&url),
            "release download redirected outside supported GitHub hosts"
        );
        let response = client
            .get(url.clone())
            .send()
            .context("Could not download the release package.")?;
        if response.status().is_redirection() {
            let location = response
                .headers()
                .get("location")
                .context("download redirect is missing its destination")?
                .to_str()?;
            url = url.join(location)?;
            continue;
        }
        ensure!(
            response.status().is_success(),
            "Release download failed ({}).",
            response.status()
        );
        final_response = Some(response);
        break;
    }
    let mut response = final_response.context("too many release download redirects")?;
    ensure!(
        response
            .content_length()
            .is_none_or(|n| n == release.asset.bytes),
        "release download size changed"
    );
    let mut file = File::create(destination)?;
    let mut hash = ring::digest::Context::new(&ring::digest::SHA256);
    let mut total = 0u64;
    let mut chunk = [0; 65536];
    let mut last = Instant::now();
    loop {
        let n = response.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        total = total
            .checked_add(n as u64)
            .context("download size overflow")?;
        ensure!(
            total <= release.asset.bytes && total <= package::DOWNLOAD_LIMIT,
            "release download exceeds its declared size"
        );
        file.write_all(&chunk[..n])?;
        hash.update(&chunk[..n]);
        if last.elapsed() >= Duration::from_secs(1) {
            progress(total, release.asset.bytes)?;
            last = Instant::now();
        }
    }
    ensure!(
        total == release.asset.bytes,
        "release download was incomplete"
    );
    if let Some(expected) = &release.asset.digest {
        let actual = hash
            .finish()
            .as_ref()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        ensure!(
            expected == &format!("sha256:{actual}"),
            "release download checksum differs from GitHub metadata"
        );
    }
    file.sync_all()?;
    progress(total, total)?;
    Ok(())
}

#[derive(Serialize, Default)]
pub struct Discovery {
    pub targets: BTreeMap<String, Vec<Release>>,
    pub errors: BTreeMap<String, String>,
}
const PAGE_SIZE: usize = 20;
const MAX_PAGES: usize = 10;

fn release_page(
    client: &reqwest::blocking::Client,
    repository: &str,
    page: usize,
) -> Result<Vec<GithubRelease>> {
    let mut url = api_url(repository, None)?;
    url.query_pairs_mut().append_pair("page", &page.to_string());
    let releases: Vec<GithubRelease> = bounded_json(request_release(client, url)?)?;
    ensure!(releases.len() <= PAGE_SIZE, "too many release records");
    Ok(releases)
}

// Publication order can differ from version order. Share each page across
// targets while keeping the request limit per repository.
fn discover(
    targets: &[(&str, &InstalledTarget)],
    experimental: bool,
    discovery: &mut Discovery,
    mut fetch: impl FnMut(usize) -> Result<Vec<GithubRelease>>,
) {
    let mut pending = targets.to_vec();
    for page in 1..=MAX_PAGES {
        let records = match fetch(page) {
            Ok(records) => records,
            Err(error) => {
                for (id, _) in pending {
                    discovery.targets.remove(id);
                    discovery.errors.insert(id.into(), error.to_string());
                }
                return;
            }
        };
        pending.retain(|&(id, target)| {
            let list = discovery.targets.entry(id.into()).or_default();
            for record in &records {
                match select(record, target, experimental) {
                    Ok(Some(release)) if !list.iter().any(|r| r.tag == release.tag) => {
                        list.push(release)
                    }
                    Ok(_) => {}
                    Err(error) => {
                        discovery.targets.remove(id);
                        discovery.errors.insert(id.into(), error.to_string());
                        return false;
                    }
                }
            }
            true
        });
        if pending.is_empty() || records.len() < PAGE_SIZE {
            return;
        }
    }
    for (id, _) in pending {
        if discovery.targets[id].is_empty() {
            discovery.targets.remove(id);
            discovery.errors.insert(id.into(),
                "No matching package in the most recent 200 releases. Use a specific release URL to check older releases.".into());
        }
    }
}

pub fn check_many(
    targets: &BTreeMap<String, InstalledTarget>,
    experimental: bool,
) -> Result<Discovery> {
    let client = paperphase_runtime::shared_http_client(Duration::from_secs(20))
        .map_err(|e| anyhow::anyhow!("{e:#}"))?;
    let mut repositories: BTreeMap<&str, Vec<(&str, &InstalledTarget)>> = BTreeMap::new();
    for (id, target) in targets {
        repositories
            .entry(&target.repository)
            .or_default()
            .push((id, target));
    }
    let mut discovery = Discovery::default();
    for (repository, targets) in repositories {
        discover(&targets, experimental, &mut discovery, |page| {
            release_page(&client, repository, page)
        });
    }
    Ok(discovery)
}

/// Retrieve a public repository's plugin index using GitHub's raw contents representation.
pub fn plugin_index(repository: &str) -> Result<Option<crate::update::plugins::Index>> {
    ensure!(
        package::repository_valid(repository),
        "invalid GitHub repository"
    );
    let url = Url::parse(&format!(
        "https://api.github.com/repos/{repository}/contents/paperphase-plugins.json"
    ))?;
    let client = paperphase_runtime::shared_http_client(Duration::from_secs(20))
        .map_err(|e| anyhow::anyhow!("{e:#}"))?;
    let response = client
        .get(url)
        .header("accept", "application/vnd.github.raw+json")
        .send()?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    bounded_json(response).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn target() -> InstalledTarget {
        InstalledTarget {
            label: "Sample plugin".into(),
            repository: "owner/plugins".into(),
            trusted_keys: Default::default(),
            target: Target::Plugin {
                connector_id: "sample.plugin".into(),
                abi: package::PLUGIN_ABI.into(),
            },
            baseline: "/tmp/local.wasm".into(),
        }
    }
    #[test]
    fn release_urls_and_download_origins_cannot_escape_the_registered_publisher() {
        assert_eq!(
            release_tag(
                "https://github.com/owner/plugins/releases/tag/feature%2Fv0.1.0+test",
                "owner/plugins"
            )
            .unwrap(),
            "feature/v0.1.0+test"
        );
        for value in [
            "http://github.com/owner/plugins/releases/tag/v1",
            "https://github.com/other/plugins/releases/tag/v1",
            "https://github.com/owner/plugins/releases/latest",
            "https://github.com@localhost/owner/plugins/releases/tag/v1",
            "https://github.com/owner/plugins/releases/tag/v1?token=anything",
        ] {
            assert!(release_tag(value, "owner/plugins").is_err());
        }
        for value in [
            "http://github.com/file",
            "https://127.0.0.1/file",
            "https://github.com.attacker.invalid/file",
            "https://github.com:8443/file",
            "https://user:pass@github.com/file",
        ] {
            assert!(!download_origin(&Url::parse(value).unwrap()));
        }
        assert!(download_origin(
            &Url::parse("https://release-assets.githubusercontent.com/file?temporary=download")
                .unwrap()
        ));
    }
    #[test]
    fn separate_plugin_releases_do_not_hide_an_older_host_or_offer_an_unrelated_plugin() {
        let plugin = target();
        let mut host = plugin.clone();
        host.target = Target::Application {
            platform: "aarch64-unknown-linux-gnu".into(),
        };
        let mut other = plugin.clone();
        other.target = Target::Plugin {
            connector_id: "other.plugin".into(),
            abi: package::PLUGIN_ABI.into(),
        };
        let release = |tag: &str, target: &InstalledTarget| GithubRelease {
            tag_name: tag.into(),
            name: None,
            body: None,
            draft: false,
            prerelease: false,
            published_at: None,
            assets: vec![GithubAsset {
                name: asset_name(&target.target),
                size: 42,
                digest: None,
            }],
        };
        let mut discovery = Discovery::default();
        discover(
            &[("app", &host), ("plugin", &plugin), ("other", &other)],
            false,
            &mut discovery,
            |page| match page {
                1 => Ok((0..PAGE_SIZE)
                    .rev()
                    .map(|patch| release(&format!("plugin-sample.plugin-v0.1.{patch}"), &plugin))
                    .collect()),
                2 => Ok(vec![
                    release("v0.1.0-foundation.3", &host),
                    release("plugin-sample.plugin-v2.0.0", &plugin),
                    release("plugin-sample.plugin-v0.1.19", &plugin),
                ]),
                _ => panic!("requested a page after the end"),
            },
        );
        assert_eq!(discovery.targets["plugin"].len(), PAGE_SIZE + 1);
        sort_for_display(discovery.targets.get_mut("plugin").unwrap(), &plugin.target);
        assert_eq!(discovery.targets["app"][0].tag, "v0.1.0-foundation.3");
        assert_eq!(
            discovery.targets["plugin"][0].tag,
            "plugin-sample.plugin-v2.0.0"
        );
        assert!(discovery.targets["other"].is_empty());
        assert!(discovery.errors.is_empty());
    }
    #[test]
    fn experimental_releases_are_opt_in_and_notes_truncate_at_a_unicode_boundary() {
        let target = target();
        let raw = GithubRelease {
            tag_name: "v0.1.0-experimental".into(),
            name: Some("Sample release".into()),
            body: Some("界".repeat(6000)),
            draft: false,
            prerelease: true,
            published_at: None,
            assets: vec![GithubAsset {
                name: asset_name(&target.target),
                size: 1024,
                digest: Some(format!("sha256:{}", "a".repeat(64))),
            }],
        };
        assert!(select(&raw, &target, false).unwrap().is_none());
        let release = select(&raw, &target, true).unwrap().unwrap();
        assert_eq!(release.notes.len(), 16383);
        assert!(release.prerelease);
    }
}
