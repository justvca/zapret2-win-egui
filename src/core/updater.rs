//! Silent background update check against GitHub Releases.

use std::time::Duration;

use serde::Deserialize;

pub const RELEASES_API_URL: &str =
    "https://api.github.com/repos/justvca/zapret2-win-egui/releases/latest";
pub const DEFAULT_RELEASE_URL: &str =
    "https://github.com/justvca/zapret2-win-egui/releases/latest";
const USER_AGENT: &str = "zapret2-gui";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateInfo {
    pub version: String,
    pub url: String,
}

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: Option<String>,
    html_url: Option<String>,
}

fn parse_version(raw: &str) -> Option<[u64; 3]> {
    let trimmed = raw.trim();
    let trimmed = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let mut parts = trimmed.split('.');
    let mut version = [0u64; 3];
    for component in &mut version {
        *component = parts.next()?.parse().ok()?;
    }
    if parts.next().is_some() {
        return None;
    }
    Some(version)
}

/// Returns true when `candidate` is strictly newer than `current`.
pub fn version_is_newer(candidate: &str, current: &str) -> bool {
    let Some(candidate) = parse_version(candidate) else {
        return false;
    };
    let Some(current) = parse_version(current) else {
        return false;
    };
    candidate > current
}

fn display_version(raw: &str) -> String {
    let trimmed = raw.trim();
    trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed)
        .to_string()
}

/// Checks the latest GitHub release. Any network, HTTP or parsing failure is
/// treated as "no update available" and stays silent in the UI.
pub async fn check_latest() -> Option<UpdateInfo> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .user_agent(USER_AGENT)
        .build()
        .ok()?;
    let response = client
        .get(RELEASES_API_URL)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let release: Release = response.json().await.ok()?;
    let tag = release.tag_name?;
    if !version_is_newer(&tag, CURRENT_VERSION) {
        return None;
    }
    Some(UpdateInfo {
        version: display_version(&tag),
        url: release
            .html_url
            .filter(|url| !url.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_RELEASE_URL.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::version_is_newer;

    #[test]
    fn newer_patch_version_is_detected() {
        assert!(version_is_newer("1.0.1", "1.0.0"));
    }

    #[test]
    fn newer_minor_version_with_v_prefix_is_detected() {
        assert!(version_is_newer("v1.1.0", "1.0.9"));
    }

    #[test]
    fn equal_versions_are_not_newer() {
        assert!(!version_is_newer("1.0.0", "v1.0.0"));
        assert!(!version_is_newer("v1.0.0", "1.0.0"));
    }

    #[test]
    fn older_versions_are_not_newer() {
        assert!(!version_is_newer("1.0.0", "1.0.1"));
        assert!(!version_is_newer("v0.9.9", "1.0.0"));
    }
}
