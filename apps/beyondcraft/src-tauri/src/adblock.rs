// File: apps/beyondcraft/src-tauri/src/adblock.rs

use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use stancraft_core::error::CoreResult;
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use url::Url;

const BASELINE_FILTERS: &str = include_str!("../resources/baseline_filters.txt");
const EASYLIST_URL: &str = "https://easylist.to/easylist/easylist.txt";
const EASYPRIVACY_URL: &str = "https://easylist.to/easylist/easyprivacy.txt";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShieldStats {
    pub enabled: bool,
    pub total_blocked: u64,
    pub filter_rules_count: usize,
    pub custom_rules_count: usize,
    pub last_updated: Option<String>,
}

pub struct ShieldEngine {
    engine: Engine,
    filter_rules_count: usize,
    custom_rules_count: usize,
    last_updated: Option<String>,
}

fn extract_host(raw_url: &str) -> Option<String> {
    Url::parse(raw_url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
}

fn is_domain_allowlisted(url: &str, allowlist: &HashSet<String>) -> bool {
    if allowlist.is_empty() {
        return false;
    }
    let Some(host) = extract_host(url) else {
        return false;
    };
    if allowlist.contains(&host) {
        return true;
    }
    allowlist
        .iter()
        .any(|d| host.ends_with(&format!(".{d}")))
}

impl ShieldEngine {
    pub fn new_with_baseline(cache_dir: &Path, custom_rules: &[String]) -> Self {
        let mut all_rules: Vec<String> = BASELINE_FILTERS
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('!'))
            .map(ToOwned::to_owned)
            .collect();

        let mut last_updated = None;
        for file_name in ["easylist.txt", "easyprivacy.txt"] {
            let cached = cache_dir.join(file_name);
            if let Ok(content) = fs::read_to_string(&cached) {
                for line in content.lines() {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() && !trimmed.starts_with('!') && !trimmed.starts_with('[')
                    {
                        all_rules.push(trimmed.to_string());
                    }
                }
                if let Ok(meta) = fs::metadata(&cached) {
                    if let Ok(modified) = meta.modified() {
                        let dt: chrono::DateTime<Utc> = modified.into();
                        last_updated = Some(dt.to_rfc3339());
                    }
                }
            }
        }

        let base_count = all_rules.len();
        let mut custom_count = 0usize;
        for rule in custom_rules {
            let trimmed = rule.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('!') {
                all_rules.push(trimmed.to_string());
                custom_count += 1;
            }
        }

        let mut filter_set = FilterSet::new(false);
        filter_set.add_filter_list(all_rules.join("\n"), ParseOptions::default());
        let engine = Engine::new_with_filter_set(filter_set);

        Self {
            engine,
            filter_rules_count: base_count,
            custom_rules_count: custom_count,
            last_updated,
        }
    }

    pub fn should_block(
        &self,
        url: &str,
        source_url: &str,
        resource_type: &str,
        allowlist: &HashSet<String>,
    ) -> bool {
        if url.starts_with("beyondcraft://")
            || url.starts_with("chrome-extension://")
            || url.starts_with("http://tauri.localhost")
            || url.starts_with("https://tauri.localhost")
        {
            return false;
        }
        if is_domain_allowlisted(source_url, allowlist) || is_domain_allowlisted(url, allowlist) {
            return false;
        }
        let Ok(req) = Request::new(url, source_url, resource_type, "GET") else {
            return false;
        };
        let res = self.engine.check_network_request(&req);
        res.filter.is_some() && res.exception.is_none()
    }

    pub fn cosmetic_css_for_url(&self, url: &str, allowlist: &HashSet<String>) -> Option<String> {
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return None;
        }
        if is_domain_allowlisted(url, allowlist) {
            return None;
        }
        let resources = self.engine.url_cosmetic_resources(url);
        if resources.hide_selectors.is_empty() {
            return None;
        }
        let mut selectors: Vec<&str> = resources
            .hide_selectors
            .iter()
            .map(String::as_str)
            .filter(|s| !s.is_empty() && !s.contains('{') && !s.contains('}'))
            .collect();
        if selectors.is_empty() {
            return None;
        }
        selectors.sort_unstable();
        let joined = selectors.join(", ");
        Some(format!("{joined} {{ display: none !important; }}"))
    }

    pub fn stats(&self, enabled: bool, total_blocked: u64) -> ShieldStats {
        ShieldStats {
            enabled,
            total_blocked,
            filter_rules_count: self.filter_rules_count,
            custom_rules_count: self.custom_rules_count,
            last_updated: self.last_updated.clone(),
        }
    }

    pub async fn refresh_remote_lists(cache_dir: &Path) -> CoreResult<usize> {
        fs::create_dir_all(cache_dir)?;
        let client = reqwest::Client::builder()
            .user_agent("BeyondCraft-Shield/0.1.0")
            .timeout(std::time::Duration::from_secs(30))
            .build()?;

        let mut total_lines = 0usize;
        for (name, url) in [
            ("easylist.txt", EASYLIST_URL),
            ("easyprivacy.txt", EASYPRIVACY_URL),
        ] {
            let text = client.get(url).send().await?.error_for_status()?.text().await?;
            let count = text
                .lines()
                .filter(|l| {
                    let t = l.trim();
                    !t.is_empty() && !t.starts_with('!') && !t.starts_with('[')
                })
                .count();
            let dest = cache_dir.join(name);
            let tmp = cache_dir.join(format!("{name}.tmp"));
            fs::write(&tmp, &text)?;
            fs::rename(&tmp, &dest)?;
            total_lines += count;
        }
        Ok(total_lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn shield_blocks_ad_script_and_generates_cosmetic_hide_css_and_respects_allowlist() {
        let tmp = TempDir::new().expect("tmp");
        let custom = vec![
            "||customtracker.example/pixel.js".to_string(),
            "example.com##.promo-popup".to_string(),
        ];
        let engine = ShieldEngine::new_with_baseline(tmp.path(), &custom);
        let empty = HashSet::new();

        assert!(engine.should_block(
            "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
            "https://example.com/",
            "script",
            &empty
        ));
        assert!(engine.should_block(
            "https://customtracker.example/pixel.js",
            "https://example.com/",
            "script",
            &empty
        ));
        assert!(!engine.should_block(
            "https://www.rust-lang.org/static/styles/app.css",
            "https://www.rust-lang.org/",
            "stylesheet",
            &empty
        ));

        let css = engine
            .cosmetic_css_for_url("https://example.com/article", &empty)
            .expect("cosmetic css expected");
        assert!(css.contains(".promo-popup"));
        assert!(css.contains("display: none !important"));

        let mut allowlist = HashSet::new();
        allowlist.insert("example.com".to_string());
        assert!(!engine.should_block(
            "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
            "https://example.com/",
            "script",
            &allowlist
        ));
        assert!(engine
            .cosmetic_css_for_url("https://example.com/article", &allowlist)
            .is_none());
    }

    #[test]
    fn shield_blocks_streaming_popunders_and_vast_ads_without_breaking_video_cdns() {
        let tmp = TempDir::new().expect("tmp");
        let engine = ShieldEngine::new_with_baseline(tmp.path(), &[]);
        let empty = HashSet::new();

        // Streaming pop-under and VAST/VPAID ad networks must be blocked
        assert!(engine.should_block(
            "https://s10.histats.com/js15_as.js",
            "https://streaming-portal.example/movie",
            "script",
            &empty
        ));
        assert!(engine.should_block(
            "https://www.highrevenuegate.com/abc123/invoke.js",
            "https://streaming-portal.example/movie",
            "script",
            &empty
        ));
        assert!(engine.should_block(
            "https://popads.net/popunder?id=99",
            "https://streaming-portal.example/movie",
            "popup",
            &empty
        ));
        assert!(engine.should_block(
            "https://imasdk.googleapis.com/js/sdkloader/ima3.js",
            "https://streaming-portal.example/movie",
            "script",
            &empty
        ));

        // Legitimate streaming video CDNs must NEVER be blocked
        assert!(!engine.should_block(
            "https://ipv4-c001.nflxvideo.net/range/12345",
            "https://www.netflix.com/watch/123",
            "media",
            &empty
        ));
        assert!(!engine.should_block(
            "https://rr1---sn.googlevideo.com/videoplayback?id=1",
            "https://www.youtube.com/watch?v=aqz-KE-bpKQ",
            "media",
            &empty
        ));
        assert!(!engine.should_block(
            "https://video-weaver.sin01.hls.ttvnw.net/v1/playlist/abc.m3u8",
            "https://www.twitch.tv/directory",
            "xmlhttprequest",
            &empty
        ));
    }
}
