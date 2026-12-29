// File: apps/beyondcraft/src-tauri/src/extensions.rs

use serde::{Deserialize, Serialize};
use serde_json::Value;
use stancraft_core::error::{CoreError, CoreResult};
use stancraft_core::updater::extract_zip_safely;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionManifestSummary {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub manifest_version: u32,
    pub default_popup: Option<String>,
    pub options_page: Option<String>,
    pub permissions: Vec<String>,
    pub compatibility_warnings: Vec<String>,
    pub install_path: PathBuf,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedUserscript {
    pub name: String,
    pub namespace: String,
    pub version: String,
    pub matches: Vec<String>,
    pub includes: Vec<String>,
    pub excludes: Vec<String>,
    pub run_at: String,
    pub code: String,
}

fn is_valid_cws_id(candidate: &str) -> bool {
    candidate.len() == 32 && candidate.bytes().all(|b| (b'a'..=b'p').contains(&b))
}

pub fn extract_extension_id(input: &str) -> CoreResult<String> {
    let trimmed = input.trim();
    let lower = trimmed.to_ascii_lowercase();
    if is_valid_cws_id(&lower) {
        return Ok(lower);
    }

    if let Ok(parsed) = Url::parse(trimmed) {
        if let Some(segments) = parsed.path_segments() {
            for seg in segments {
                let s = seg.to_ascii_lowercase();
                if is_valid_cws_id(&s) {
                    return Ok(s);
                }
            }
        }
    }

    Err(CoreError::InvalidInput(format!(
        "Invalid Chrome Web Store URL or 32-char extension ID ([a-p]{{32}}): {input}"
    )))
}

pub fn parse_crx_zip_offset(bytes: &[u8]) -> CoreResult<usize> {
    if bytes.len() < 12 {
        return Err(CoreError::InvalidInput(
            "CRX payload is too short (< 12 bytes)".to_string(),
        ));
    }
    if &bytes[0..4] != b"Cr24" {
        return Err(CoreError::InvalidInput(
            "Invalid CRX magic header (expected 'Cr24')".to_string(),
        ));
    }
    let version = u32::from_le_bytes(bytes[4..8].try_into().expect("4 bytes"));
    let offset = match version {
        3 => {
            let header_len = u32::from_le_bytes(bytes[8..12].try_into().expect("4 bytes")) as usize;
            12usize.checked_add(header_len)
        }
        2 => {
            if bytes.len() < 16 {
                return Err(CoreError::InvalidInput("Truncated CRX2 header".to_string()));
            }
            let pk_len = u32::from_le_bytes(bytes[8..12].try_into().expect("4 bytes")) as usize;
            let sig_len = u32::from_le_bytes(bytes[12..16].try_into().expect("4 bytes")) as usize;
            16usize.checked_add(pk_len).and_then(|v| v.checked_add(sig_len))
        }
        other => {
            return Err(CoreError::InvalidInput(format!(
                "Unsupported CRX version: {other}"
            )));
        }
    };

    let zip_start = offset.ok_or_else(|| CoreError::InvalidInput("CRX header length overflow".to_string()))?;
    if zip_start + 4 > bytes.len() || &bytes[zip_start..zip_start + 2] != b"PK" {
        return Err(CoreError::InvalidInput(
            "CRX header is truncated or ZIP payload signature 'PK' not found".to_string(),
        ));
    }
    Ok(zip_start)
}

pub fn inspect_manifest(ext_id: &str, ext_dir: &Path) -> CoreResult<ExtensionManifestSummary> {
    let manifest_path = ext_dir.join("manifest.json");
    if !manifest_path.exists() {
        return Err(CoreError::NotFound(format!(
            "manifest.json not found in {}",
            ext_dir.display()
        )));
    }
    let raw = fs::read_to_string(&manifest_path)?;
    let val: Value = serde_json::from_str(&raw)?;
    let manifest_version = val
        .get("manifest_version")
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    if manifest_version != 3 {
        return Err(CoreError::InvalidInput(format!(
            "Unsupported manifest_version {manifest_version}: WebView2 requires Manifest V3 extensions."
        )));
    }

    let name = val
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(ext_id)
        .to_string();
    let version = val
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("0.0.0")
        .to_string();
    let description = val
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let default_popup = val
        .get("action")
        .and_then(|a| a.get("default_popup"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let options_page = val
        .get("options_page")
        .and_then(Value::as_str)
        .or_else(|| {
            val.get("options_ui")
                .and_then(|o| o.get("page"))
                .and_then(Value::as_str)
        })
        .map(ToOwned::to_owned);

    let permissions: Vec<String> = val
        .get("permissions")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(ToOwned::to_owned))
                .collect()
        })
        .unwrap_or_default();

    let mut compatibility_warnings = Vec::new();
    for restricted in ["sidePanel", "omnibox", "tabs", "activeTab", "tabGroups", "bookmarks"] {
        if permissions.iter().any(|p| p == restricted) {
            compatibility_warnings.push(format!(
                "Uses Chrome API '{restricted}' which has partial or restricted support inside WebView2."
            ));
        }
    }
    if val.get("omnibox").is_some() {
        compatibility_warnings.push(
            "Declares Chrome omnibox keyword integration, which WebView2 does not expose natively."
                .to_string(),
        );
    }
    if val.get("side_panel").is_some() {
        compatibility_warnings.push(
            "Declares Chrome Side Panel UI, which is not natively mounted by WebView2."
                .to_string(),
        );
    }

    Ok(ExtensionManifestSummary {
        id: ext_id.to_string(),
        name,
        version,
        description,
        manifest_version,
        default_popup,
        options_page,
        permissions,
        compatibility_warnings,
        install_path: ext_dir.to_path_buf(),
        enabled: true,
    })
}

pub fn install_crx3_bytes(
    ext_id: &str,
    crx_bytes: &[u8],
    extensions_root: &Path,
) -> CoreResult<ExtensionManifestSummary> {
    let valid_id = extract_extension_id(ext_id)?;
    let zip_offset = parse_crx_zip_offset(crx_bytes)?;
    let zip_slice = &crx_bytes[zip_offset..];

    fs::create_dir_all(extensions_root)?;
    let staging_dir = extensions_root.join(format!(".staging-{valid_id}"));
    if staging_dir.exists() {
        fs::remove_dir_all(&staging_dir)?;
    }
    let tmp_zip = extensions_root.join(format!(".tmp-{valid_id}.zip"));
    fs::write(&tmp_zip, zip_slice)?;

    let extract_res = extract_zip_safely(&tmp_zip, &staging_dir);
    let _ = fs::remove_file(&tmp_zip);
    if let Err(err) = extract_res {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err(err);
    }

    let summary = match inspect_manifest(&valid_id, &staging_dir) {
        Ok(s) => s,
        Err(err) => {
            let _ = fs::remove_dir_all(&staging_dir);
            return Err(err);
        }
    };

    let final_dir = extensions_root.join(&valid_id);
    if final_dir.exists() {
        fs::remove_dir_all(&final_dir)?;
    }
    fs::rename(&staging_dir, &final_dir)?;

    Ok(ExtensionManifestSummary {
        install_path: final_dir,
        ..summary
    })
}

fn copy_dir_all(src: &Path, dst: &Path) -> CoreResult<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            copy_dir_all(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

pub fn safe_remove_extension_dir(extensions_root: &Path, ext_id: &str) -> CoreResult<()> {
    use std::path::Component;

    let trimmed = ext_id.trim();
    if trimmed.is_empty() || trimmed.starts_with('.') {
        return Err(CoreError::SecurityViolation(format!(
            "Invalid extension id for removal: {ext_id}"
        )));
    }
    let mut comps = Path::new(trimmed).components();
    match (comps.next(), comps.next()) {
        (Some(Component::Normal(_)), None) => {}
        _ => {
            return Err(CoreError::SecurityViolation(format!(
                "Extension id must be a single normal directory name: {ext_id}"
            )));
        }
    }

    let canon_root = extensions_root.canonicalize()?;
    let target = extensions_root.join(trimmed);
    if !target.exists() {
        return Ok(());
    }
    let canon_target = target.canonicalize()?;
    if !canon_target.starts_with(&canon_root) || canon_target == canon_root {
        return Err(CoreError::SecurityViolation(format!(
            "Refusing to remove directory outside extensions root: {}",
            canon_target.display()
        )));
    }
    fs::remove_dir_all(&canon_target)?;
    Ok(())
}

pub fn install_unpacked_folder(
    source_folder: &Path,
    extensions_root: &Path,
) -> CoreResult<ExtensionManifestSummary> {
    if !source_folder.exists() || !source_folder.is_dir() {
        return Err(CoreError::NotFound(format!(
            "Extension folder not found: {}",
            source_folder.display()
        )));
    }
    let raw_name = source_folder
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unpacked");
    let slug: String = raw_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let ext_id = if slug.trim_matches('-').is_empty() {
        format!("local-{}", uuid::Uuid::new_v4().simple())
    } else {
        slug.trim_matches('-').to_string()
    };

    let _ = inspect_manifest(&ext_id, source_folder)?;
    fs::create_dir_all(extensions_root)?;
    let final_dir = extensions_root.join(&ext_id);

    // If user reloads an extension already stored at final_dir, inspect in place without deleting!
    if final_dir.exists() {
        if let (Ok(canon_src), Ok(canon_dst)) = (source_folder.canonicalize(), final_dir.canonicalize()) {
            if canon_src == canon_dst {
                return inspect_manifest(&ext_id, &final_dir);
            }
        }
    }

    let staging_dir = extensions_root.join(format!(".staging-{ext_id}"));
    if staging_dir.exists() {
        let _ = fs::remove_dir_all(&staging_dir);
    }
    copy_dir_all(source_folder, &staging_dir)?;
    if final_dir.exists() {
        fs::remove_dir_all(&final_dir)?;
    }
    fs::rename(&staging_dir, &final_dir)?;
    inspect_manifest(&ext_id, &final_dir)
}

pub fn list_installed_extensions(extensions_root: &Path) -> Vec<ExtensionManifestSummary> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(extensions_root) else {
        return out;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_dir() {
            continue;
        }
        let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        if let Ok(summary) = inspect_manifest(name, &p) {
            out.push(summary);
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub async fn download_crx3_from_cws(ext_id: &str, chrome_version: &str) -> CoreResult<Vec<u8>> {
    let id = extract_extension_id(ext_id)?;
    let ver = if chrome_version.trim().is_empty() {
        "131.0.0.0"
    } else {
        chrome_version.trim()
    };
    let url = format!(
        "https://clients2.google.com/service/update2/crx?response=redirect&os=win&arch=x64&os_arch=x86_64&nacl_arch=x86-64&prod=chrome&prodchannel=unknown&prodversion={ver}&lang=en-US&acceptformat=crx2,crx3&x=id%3D{id}%26installsource%3Dondemand%26uc"
    );
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .timeout(std::time::Duration::from_secs(30))
        .build()?;
    let bytes = client.get(&url).send().await?.error_for_status()?.bytes().await?;
    Ok(bytes.to_vec())
}

pub fn parse_userscript_header(source_code: &str) -> ParsedUserscript {
    let mut name = "Untitled Userscript".to_string();
    let mut namespace = "beyondcraft.local".to_string();
    let mut version = "0.1.0".to_string();
    let mut matches = Vec::new();
    let mut includes = Vec::new();
    let mut excludes = Vec::new();
    let mut run_at = "document-end".to_string();

    let mut in_meta = false;
    for line in source_code.lines() {
        let trimmed = line.trim();
        if trimmed.contains("==UserScript==") {
            in_meta = true;
            continue;
        }
        if trimmed.contains("==/UserScript==") {
            break;
        }
        if !in_meta {
            continue;
        }
        let body = trimmed.trim_start_matches("//").trim();
        if let Some(rest) = body.strip_prefix('@') {
            let mut parts = rest.splitn(2, char::is_whitespace);
            let key = parts.next().unwrap_or("").trim();
            let val = parts.next().unwrap_or("").trim();
            if val.is_empty() {
                continue;
            }
            match key {
                "name" => name = val.to_string(),
                "namespace" => namespace = val.to_string(),
                "version" => version = val.to_string(),
                "match" => matches.push(val.to_string()),
                "include" => includes.push(val.to_string()),
                "exclude" => excludes.push(val.to_string()),
                "run-at" => run_at = val.to_string(),
                _ => {}
            }
        }
    }

    ParsedUserscript {
        name,
        namespace,
        version,
        matches,
        includes,
        excludes,
        run_at,
        code: source_code.to_string(),
    }
}

fn wildcard_matches(pattern: &str, text: &str) -> bool {
    if pattern == "*" || pattern == "<all_urls>" {
        return true;
    }
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == text;
    }
    let mut cursor = 0usize;
    for (idx, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if idx == 0 {
            if !text.starts_with(part) {
                return false;
            }
            cursor = part.len();
        } else if idx == parts.len() - 1 {
            if !text[cursor..].ends_with(part) {
                return false;
            }
            cursor = text.len();
        } else if let Some(found) = text[cursor..].find(part) {
            cursor += found + part.len();
        } else {
            return false;
        }
    }
    true
}

pub fn url_matches_userscript(script: &ParsedUserscript, url: &str) -> bool {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return false;
    }
    if script.excludes.iter().any(|p| wildcard_matches(p, url)) {
        return false;
    }
    if script.matches.is_empty() && script.includes.is_empty() {
        return false;
    }
    script
        .matches
        .iter()
        .chain(script.includes.iter())
        .any(|p| wildcard_matches(p, url))
}

/// Wraps a userscript in an isolated IIFE providing safe GM_* APIs (no CORS-bypassing XHR)
/// backed by scoped per-script `window.localStorage` so external tabs keep `IsWebMessageEnabled(false)`
/// with zero `window.chrome.webview` footprint.
pub fn build_injected_userscript_js(
    script_id: &str,
    parsed: &ParsedUserscript,
    initial_kv: &HashMap<String, String>,
) -> String {
    let kv_json = serde_json::to_string(initial_kv).unwrap_or_else(|_| "{}".to_string());
    let info_json = serde_json::json!({
        "script": {
            "name": parsed.name,
            "namespace": parsed.namespace,
            "version": parsed.version,
        },
        "scriptHandler": "BeyondCraft",
        "version": "0.1.0",
    })
    .to_string();
    let id_json = serde_json::to_string(script_id).unwrap_or_else(|_| "\"\"".to_string());

    format!(
        r#"(function() {{
  "use strict";
  const __bcScriptId = {id_json};
  const __bcPrefix = "__bc_us_" + __bcScriptId + ":";
  const __bcStore = Object.assign(Object.create(null), {kv_json});
  try {{
    for (let i = 0; i < window.localStorage.length; i++) {{
      const rawKey = window.localStorage.key(i);
      if (rawKey && rawKey.startsWith(__bcPrefix)) {{
        const val = window.localStorage.getItem(rawKey);
        if (val !== null) {{
          __bcStore[rawKey.slice(__bcPrefix.length)] = val;
        }}
      }}
    }}
  }} catch (_) {{}}
  const GM_info = {info_json};
  function GM_addStyle(cssText) {{
    const el = document.createElement("style");
    el.setAttribute("data-beyondcraft-userscript", __bcScriptId);
    el.textContent = String(cssText || "");
    (document.head || document.documentElement).appendChild(el);
    return el;
  }}
  function GM_getValue(key, defaultValue) {{
    const k = String(key);
    return Object.prototype.hasOwnProperty.call(__bcStore, k) ? __bcStore[k] : defaultValue;
  }}
  function GM_setValue(key, value) {{
    const k = String(key);
    const v = String(value);
    __bcStore[k] = v;
    try {{
      window.localStorage.setItem(__bcPrefix + k, v);
    }} catch (_) {{}}
  }}
  function GM_deleteValue(key) {{
    const k = String(key);
    delete __bcStore[k];
    try {{
      window.localStorage.removeItem(__bcPrefix + k);
    }} catch (_) {{}}
  }}
  function GM_listValues() {{
    return Object.keys(__bcStore);
  }}
  try {{
{code}
  }} catch (err) {{
    console.error("[BeyondCraft Userscript Error]", __bcScriptId, err);
  }}
}})();"#,
        code = parsed.code
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use stancraft_core::error::CoreError;
    use std::io::{Cursor, Write};
    use tempfile::TempDir;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn make_crx3_with_files(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zip_buf = Cursor::new(Vec::new());
        {
            let mut w = ZipWriter::new(&mut zip_buf);
            for (name, data) in files {
                w.start_file(*name, SimpleFileOptions::default())
                    .expect("start");
                w.write_all(data).expect("write");
            }
            w.finish().expect("finish");
        }
        let header_payload = b"protobuf-header-bytes";
        let mut crx = Vec::new();
        crx.extend_from_slice(b"Cr24");
        crx.extend_from_slice(&3u32.to_le_bytes());
        crx.extend_from_slice(&(header_payload.len() as u32).to_le_bytes());
        crx.extend_from_slice(header_payload);
        crx.extend_from_slice(&zip_buf.into_inner());
        crx
    }

    #[test]
    fn extract_extension_id_handles_cws_urls_with_query_params_and_rejects_invalid_ids() {
        let valid_id = "cjpalhdlnbpafiamejdnhcphjbkeiagm";
        assert_eq!(extract_extension_id(valid_id).expect("raw id"), valid_id);
        assert_eq!(
            extract_extension_id(&format!(
                "https://chromewebstore.google.com/detail/ublock-origin-lite/{valid_id}?hl=en&utm_source=ext"
            ))
            .expect("cws url"),
            valid_id
        );
        assert!(extract_extension_id("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz").is_err());
        assert!(extract_extension_id("short-id").is_err());
    }

    #[test]
    fn parse_crx_zip_offset_parses_valid_crx3_and_rejects_bad_magic_or_truncated_header() {
        let crx = make_crx3_with_files(&[("manifest.json", b"{}")]);
        let offset = parse_crx_zip_offset(&crx).expect("valid crx3");
        assert_eq!(&crx[offset..offset + 2], b"PK");

        assert!(parse_crx_zip_offset(b"NOPE1234567890").is_err());
        let mut truncated = Vec::new();
        truncated.extend_from_slice(b"Cr24");
        truncated.extend_from_slice(&3u32.to_le_bytes());
        truncated.extend_from_slice(&9999u32.to_le_bytes());
        assert!(parse_crx_zip_offset(&truncated).is_err());
    }

    #[test]
    fn install_crx3_bytes_rejects_zip_slip_and_rejects_mv2_manifest() {
        let tmp = TempDir::new().expect("tmp");
        let id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

        let evil_crx = make_crx3_with_files(&[("../../escape.txt", b"bad")]);
        let err = install_crx3_bytes(id, &evil_crx, tmp.path()).expect_err("block zip-slip");
        assert!(matches!(err, CoreError::SecurityViolation(_)));

        let mv2_crx = make_crx3_with_files(&[(
            "manifest.json",
            br#"{"manifest_version": 2, "name": "Old MV2", "version": "1.0"}"#,
        )]);
        let mv2_err = install_crx3_bytes(id, &mv2_crx, tmp.path()).expect_err("block mv2");
        assert!(matches!(mv2_err, CoreError::InvalidInput(_)));
    }

    #[test]
    fn inspect_manifest_flags_chrome_only_apis_as_compatibility_warnings() {
        let tmp = TempDir::new().expect("tmp");
        let id = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let mv3_crx = make_crx3_with_files(&[(
            "manifest.json",
            br#"{
                "manifest_version": 3,
                "name": "Power Helper",
                "version": "2.1.0",
                "description": "Test MV3",
                "permissions": ["storage", "tabs", "sidePanel", "activeTab"],
                "action": { "default_popup": "popup.html" }
            }"#,
        )]);
        let summary = install_crx3_bytes(id, &mv3_crx, tmp.path()).expect("install mv3");
        assert_eq!(summary.name, "Power Helper");
        assert_eq!(summary.default_popup.as_deref(), Some("popup.html"));
        assert!(!summary.compatibility_warnings.is_empty());
    }

    #[test]
    fn userscript_parser_and_matcher_supports_match_exclude_and_wraps_safe_gm_apis_without_xhr() {
        let src = r#"// ==UserScript==
// @name        GitHub Wide
// @namespace   stancraft
// @version     1.2.0
// @match       https://github.com/*
// @exclude     https://github.com/settings/*
// @run-at      document-end
// ==/UserScript==
GM_addStyle('body { max-width: 100%; }');
"#;
        let parsed = parse_userscript_header(src);
        assert_eq!(parsed.name, "GitHub Wide");
        assert!(url_matches_userscript(
            &parsed,
            "https://github.com/storytold/craft-anything"
        ));
        assert!(!url_matches_userscript(
            &parsed,
            "https://github.com/settings/profile"
        ));
        assert!(!url_matches_userscript(&parsed, "https://google.com/"));

        let wrapped = build_injected_userscript_js("us-1", &parsed, &HashMap::new());
        assert!(wrapped.contains("GM_addStyle"));
        assert!(wrapped.contains("GM_getValue"));
        assert!(wrapped.contains("localStorage"));
        assert!(!wrapped.contains("GM_xmlhttpRequest"));
        assert!(!wrapped.contains("chrome?.webview"));
    }

    #[test]
    fn safe_remove_extension_dir_blocks_parent_traversal_and_removes_valid_child() {
        let tmp = TempDir::new().expect("tmp");
        let root = tmp.path().join("extensions");
        let valid_ext = root.join("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
        let sibling = tmp.path().join("keep_me");
        fs::create_dir_all(&valid_ext).expect("mkdir ext");
        fs::create_dir_all(&sibling).expect("mkdir sibling");
        fs::write(sibling.join("important.db"), b"keep").expect("write");

        assert!(safe_remove_extension_dir(&root, "..").is_err());
        assert!(safe_remove_extension_dir(&root, "../keep_me").is_err());
        assert!(sibling.join("important.db").exists());

        safe_remove_extension_dir(&root, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").expect("remove ok");
        assert!(!valid_ext.exists());
    }

    #[test]
    fn install_unpacked_folder_in_place_does_not_delete_source() {
        let tmp = TempDir::new().expect("tmp");
        let ext_dir = tmp.path().join("my-ext");
        fs::create_dir_all(&ext_dir).expect("mkdir");
        fs::write(
            ext_dir.join("manifest.json"),
            br#"{"manifest_version": 3, "name": "My Ext", "version": "1.0.0"}"#,
        )
        .expect("write");

        let summary = install_unpacked_folder(&ext_dir, tmp.path()).expect("in-place ok");
        assert_eq!(summary.name, "My Ext");
        assert!(ext_dir.join("manifest.json").exists());
    }
}
