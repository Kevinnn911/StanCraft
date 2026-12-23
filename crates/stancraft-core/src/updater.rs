// File: crates/stancraft-core/src/updater.rs

use crate::error::{CoreError, CoreResult};
use crate::paths::SuitePaths;
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use zip::ZipArchive;

const USER_AGENT: &str = "StanCraft-Launcher/0.1.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetKind {
    PortableZip,
    StandaloneExe,
    ExternalInstaller,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseCheckResult {
    pub repo: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
    pub asset_kind: Option<AssetKind>,
    pub checksum_url: Option<String>,
    pub published_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallOutcome {
    pub installed_version: String,
    pub install_dir: PathBuf,
    pub executable_path: PathBuf,
    pub sha256_hex: String,
    pub checksum_verified: bool,
    pub asset_kind: AssetKind,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    published_at: Option<String>,
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

pub fn classify_windows_asset(asset_name: &str) -> Option<AssetKind> {
    let lower = asset_name.to_ascii_lowercase();

    // Exclude non-Windows platforms and non-x64 architectures
    for excluded in [
        "linux", "darwin", "macos", "osx", "apple", "freebsd", "android", "appimage", ".deb",
        ".rpm", ".dmg", ".pkg", ".tar.gz", ".tar.xz", "arm64", "aarch64", "x86.", "i686", "win32",
        "ia32",
    ] {
        if lower.contains(excluded) {
            return None;
        }
    }

    if lower.ends_with(".msi") {
        return Some(AssetKind::ExternalInstaller);
    }

    if lower.ends_with(".exe") {
        if lower.contains("setup") || lower.contains("installer") || lower.contains("nsis") {
            return Some(AssetKind::ExternalInstaller);
        }
        return Some(AssetKind::StandaloneExe);
    }

    if lower.ends_with(".zip") {
        // Accept Windows zip archives (explicit windows/win/x64/x86_64 or generic zip without excluded platform)
        if lower.contains("win")
            || lower.contains("x86_64")
            || lower.contains("x64")
            || lower.contains("amd64")
            || !lower.contains("src")
        {
            return Some(AssetKind::PortableZip);
        }
    }

    None
}

fn parse_semver_lenient(raw: &str) -> Option<Version> {
    let cleaned = raw.trim().trim_start_matches(['v', 'V']);
    if let Ok(v) = Version::parse(cleaned) {
        return Some(v);
    }
    let parts: Vec<&str> = cleaned.split('.').collect();
    if parts.len() == 2 {
        let padded = format!("{}.{}.0", parts[0], parts[1]);
        return Version::parse(&padded).ok();
    }
    if parts.len() >= 4 {
        let trimmed = format!("{}.{}.{}", parts[0], parts[1], parts[2]);
        return Version::parse(&trimmed).ok();
    }
    None
}

pub fn is_newer_version(installed: &str, latest: &str) -> bool {
    match (parse_semver_lenient(installed), parse_semver_lenient(latest)) {
        (Some(inst), Some(lat)) => lat > inst,
        _ => {
            let a = installed.trim().trim_start_matches(['v', 'V']);
            let b = latest.trim().trim_start_matches(['v', 'V']);
            !b.is_empty() && a != b
        }
    }
}

fn is_sha256_hex(token: &str) -> bool {
    token.len() == 64 && token.chars().all(|c| c.is_ascii_hexdigit())
}

pub fn parse_checksum_file(content: &str, asset_name: &str) -> Option<String> {
    let trimmed = content.trim();
    if is_sha256_hex(trimmed) {
        return Some(trimmed.to_ascii_lowercase());
    }

    let target_lower = asset_name.to_ascii_lowercase();
    for line in trimmed.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let first = parts.next()?;
        let rest: String = parts.collect::<Vec<_>>().join(" ");
        let rest_clean = rest.trim_start_matches('*').to_ascii_lowercase();

        if is_sha256_hex(first)
            && (rest_clean == target_lower || rest_clean.ends_with(&format!("/{target_lower}")))
        {
            return Some(first.to_ascii_lowercase());
        }
    }

    None
}

pub fn compute_sha256_hex(file_path: &Path) -> CoreResult<String> {
    let mut file = File::open(file_path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn verify_sha256(file_path: &Path, expected_hex: &str) -> CoreResult<String> {
    let actual = compute_sha256_hex(file_path)?;
    let expected = expected_hex.trim().to_ascii_lowercase();
    if actual != expected {
        return Err(CoreError::VerificationFailed(format!(
            "SHA-256 mismatch: expected {expected}, got {actual}"
        )));
    }
    Ok(actual)
}

fn sanitize_zip_entry_path(raw_name: &str) -> CoreResult<PathBuf> {
    let normalized = raw_name.replace('\\', "/");
    let path = Path::new(&normalized);
    let mut clean = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Normal(seg) => clean.push(seg),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(CoreError::SecurityViolation(format!(
                    "Blocked unsafe ZIP path traversal entry: {raw_name}"
                )));
            }
        }
    }
    if clean.as_os_str().is_empty() {
        return Err(CoreError::SecurityViolation(format!(
            "Blocked empty ZIP entry path: {raw_name}"
        )));
    }
    Ok(clean)
}

pub fn extract_zip_safely(zip_path: &Path, dest_dir: &Path) -> CoreResult<Vec<PathBuf>> {
    fs::create_dir_all(dest_dir)?;
    let canonical_root = dest_dir.canonicalize()?;

    let file = File::open(zip_path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut extracted = Vec::new();

    // First pass: validate every entry before writing anything to disk
    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        let _ = sanitize_zip_entry_path(entry.name())?;
    }

    // Second pass: extract safely
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let rel = sanitize_zip_entry_path(entry.name())?;
        let out_path = canonical_root.join(&rel);

        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
            continue;
        }

        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
            let canonical_parent = parent.canonicalize()?;
            if !canonical_parent.starts_with(&canonical_root) {
                return Err(CoreError::SecurityViolation(format!(
                    "ZIP extraction escaped target root: {}",
                    out_path.display()
                )));
            }
        }

        let mut out_file = File::create(&out_path)?;
        io::copy(&mut entry, &mut out_file)?;
        extracted.push(out_path);
    }

    Ok(extracted)
}

fn validate_github_repo(repo: &str) -> CoreResult<String> {
    let trimmed = repo.trim().trim_matches('/');
    let parts: Vec<&str> = trimmed.split('/').collect();
    if parts.len() != 2
        || parts.iter().any(|p| {
            p.is_empty()
                || !p
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        })
    {
        return Err(CoreError::InvalidInput(format!(
            "Invalid GitHub repository slug (expected owner/repo): {repo}"
        )));
    }
    Ok(format!("{}/{}", parts[0], parts[1]))
}

fn build_http_client() -> CoreResult<reqwest::Client> {
    let client = reqwest::Client::builder().user_agent(USER_AGENT).build()?;
    Ok(client)
}

pub async fn check_github_release(
    repo: &str,
    installed_version: &str,
) -> CoreResult<ReleaseCheckResult> {
    let slug = validate_github_repo(repo)?;
    let url = format!("https://api.github.com/repos/{slug}/releases/latest");
    let client = build_http_client()?;
    let resp = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?
        .error_for_status()?;

    let release: GitHubRelease = resp.json().await?;
    let latest_version = release.tag_name.trim_start_matches(['v', 'V']).to_string();
    let update_available = is_newer_version(installed_version, &release.tag_name);

    // Prioritize PortableZip > StandaloneExe > ExternalInstaller
    let mut best: Option<(&GitHubAsset, AssetKind)> = None;
    for asset in &release.assets {
        if let Some(kind) = classify_windows_asset(&asset.name) {
            let replace = matches!(
                (&best, kind),
                (None, _)
                    | (
                        Some((_, AssetKind::ExternalInstaller)),
                        AssetKind::PortableZip | AssetKind::StandaloneExe
                    )
                    | (Some((_, AssetKind::StandaloneExe)), AssetKind::PortableZip)
            );
            if replace {
                best = Some((asset, kind));
            }
        }
    }

    let checksum_url = release.assets.iter().find_map(|a| {
        let lower = a.name.to_ascii_lowercase();
        let matches_asset = best
            .as_ref()
            .map(|(b, _)| lower == format!("{}.sha256", b.name.to_ascii_lowercase()))
            .unwrap_or(false);
        if matches_asset
            || lower.contains("sha256")
            || lower.contains("checksums")
            || lower.ends_with(".sha256sum")
        {
            Some(a.browser_download_url.clone())
        } else {
            None
        }
    });

    Ok(ReleaseCheckResult {
        repo: slug,
        latest_version,
        update_available,
        release_url: release.html_url,
        asset_name: best.map(|(a, _)| a.name.clone()),
        asset_url: best.map(|(a, _)| a.browser_download_url.clone()),
        asset_kind: best.map(|(_, k)| k),
        checksum_url,
        published_at: release.published_at,
    })
}

fn find_primary_executable(extracted_files: &[PathBuf]) -> Option<PathBuf> {
    let mut candidates: Vec<&PathBuf> = extracted_files
        .iter()
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("exe"))
                .unwrap_or(false)
        })
        .collect();

    // Prefer non-cli, non-uninstaller GUI executables
    candidates.sort_by_key(|p| {
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if name.contains("unins") {
            3
        } else if name.contains("-cli") || name.contains("_cli") {
            2
        } else {
            0
        }
    });

    candidates.first().map(|p| (*p).clone())
}

pub fn sanitize_asset_filename(raw: &str) -> CoreResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
        || trimmed.starts_with('.')
    {
        return Err(CoreError::SecurityViolation(format!(
            "Invalid or unsafe release asset filename: {raw}"
        )));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+' | ' '))
    {
        return Err(CoreError::SecurityViolation(format!(
            "Release asset filename contains disallowed characters: {raw}"
        )));
    }
    Ok(trimmed.to_string())
}

pub fn install_zip_atomically(zip_path: &Path, install_dir: &Path) -> CoreResult<PathBuf> {
    let parent = install_dir
        .parent()
        .ok_or_else(|| CoreError::InvalidInput("Install directory missing parent".to_string()))?;
    fs::create_dir_all(parent)?;
    let dir_name = install_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("app");
    let staging_dir = parent.join(format!(".staging-{dir_name}"));
    if staging_dir.exists() {
        let _ = fs::remove_dir_all(&staging_dir);
    }

    let extracted = match extract_zip_safely(zip_path, &staging_dir) {
        Ok(files) => files,
        Err(err) => {
            let _ = fs::remove_dir_all(&staging_dir);
            return Err(err);
        }
    };

    let staged_exe = match find_primary_executable(&extracted) {
        Some(exe) => exe,
        None => {
            let _ = fs::remove_dir_all(&staging_dir);
            return Err(CoreError::NotFound(
                "Extracted ZIP contained no .exe binary".to_string(),
            ));
        }
    };

    let rel_exe = staged_exe
        .strip_prefix(staging_dir.canonicalize()?)
        .unwrap_or(&staged_exe)
        .to_path_buf();

    let backup_dir = parent.join(format!(".backup-{dir_name}"));
    if backup_dir.exists() {
        let _ = fs::remove_dir_all(&backup_dir);
    }
    let had_existing = install_dir.exists();
    if had_existing {
        fs::rename(install_dir, &backup_dir)?;
    }

    if let Err(err) = fs::rename(&staging_dir, install_dir) {
        if had_existing && backup_dir.exists() {
            let _ = fs::rename(&backup_dir, install_dir);
        }
        let _ = fs::remove_dir_all(&staging_dir);
        return Err(err.into());
    }

    if backup_dir.exists() {
        let _ = fs::remove_dir_all(&backup_dir);
    }

    Ok(install_dir.join(rel_exe))
}

pub async fn download_and_install_release<F>(
    paths: &SuitePaths,
    app_id: &str,
    release: &ReleaseCheckResult,
    on_progress: F,
) -> CoreResult<InstallOutcome>
where
    F: Fn(u64, Option<u64>) + Send + Sync,
{
    let raw_asset_name = release
        .asset_name
        .as_deref()
        .ok_or_else(|| CoreError::NotFound("No compatible Windows x64 asset found".to_string()))?;
    let asset_name = sanitize_asset_filename(raw_asset_name)?;
    let asset_url = release
        .asset_url
        .as_deref()
        .ok_or_else(|| CoreError::NotFound("Release asset download URL missing".to_string()))?;
    let asset_kind = release
        .asset_kind
        .ok_or_else(|| CoreError::NotFound("Release asset kind missing".to_string()))?;

    let safe_id: String = app_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if safe_id.is_empty() {
        return Err(CoreError::InvalidInput("Invalid app_id".to_string()));
    }

    let client = build_http_client()?;
    let mut response = client.get(asset_url).send().await?.error_for_status()?;
    let total_bytes = response.content_length();

    fs::create_dir_all(&paths.downloads_dir)?;
    let download_file = paths.downloads_dir.join(&asset_name);
    let mut out = File::create(&download_file)?;
    let mut downloaded = 0u64;

    while let Some(chunk) = response.chunk().await? {
        out.write_all(&chunk)?;
        downloaded = downloaded.saturating_add(chunk.len() as u64);
        on_progress(downloaded, total_bytes);
    }
    out.flush()?;
    drop(out);

    let mut checksum_verified = false;
    let sha256_hex = if let Some(checksum_url) = &release.checksum_url {
        let cs_text = client.get(checksum_url).send().await?.text().await?;
        if let Some(expected) = parse_checksum_file(&cs_text, &asset_name) {
            checksum_verified = true;
            verify_sha256(&download_file, &expected)?
        } else {
            compute_sha256_hex(&download_file)?
        }
    } else {
        compute_sha256_hex(&download_file)?
    };

    let install_dir = paths.apps_dir.join(&safe_id);
    match asset_kind {
        AssetKind::PortableZip => {
            let exe = install_zip_atomically(&download_file, &install_dir)?;
            Ok(InstallOutcome {
                installed_version: release.latest_version.clone(),
                install_dir,
                executable_path: exe,
                sha256_hex,
                checksum_verified,
                asset_kind,
            })
        }
        AssetKind::StandaloneExe => {
            fs::create_dir_all(&install_dir)?;
            let target_exe = install_dir.join(&asset_name);
            let tmp_exe = install_dir.join(format!(".tmp-{asset_name}"));
            fs::copy(&download_file, &tmp_exe)?;
            fs::rename(&tmp_exe, &target_exe)?;
            Ok(InstallOutcome {
                installed_version: release.latest_version.clone(),
                install_dir,
                executable_path: target_exe,
                sha256_hex,
                checksum_verified,
                asset_kind,
            })
        }
        AssetKind::ExternalInstaller => Ok(InstallOutcome {
            installed_version: release.latest_version.clone(),
            install_dir: paths.downloads_dir.clone(),
            executable_path: download_file,
            sha256_hex,
            checksum_verified,
            asset_kind,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::CoreError;
    use std::fs;
    use std::io::Write;
    use tempfile::TempDir;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    #[test]
    fn classify_windows_asset_distinguishes_zip_standalone_and_msi_setup() {
        assert_eq!(
            classify_windows_asset("craft-anything-0.8.0-windows-x86_64.zip"),
            Some(AssetKind::PortableZip)
        );
        assert_eq!(
            classify_windows_asset("tool-win64.exe"),
            Some(AssetKind::StandaloneExe)
        );
        assert_eq!(
            classify_windows_asset("tool-setup-x64.exe"),
            Some(AssetKind::ExternalInstaller)
        );
        assert_eq!(
            classify_windows_asset("tool-x64.msi"),
            Some(AssetKind::ExternalInstaller)
        );
        assert_eq!(classify_windows_asset("tool-linux-x86_64.tar.gz"), None);
        assert_eq!(classify_windows_asset("tool-arm64-windows.zip"), None);
    }

    #[test]
    fn parse_checksum_file_extracts_matching_sha256_hash() {
        let hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let content = format!(
            "0000000000000000000000000000000000000000000000000000000000000000  other.zip\n{hash}  craft-windows-x64.zip\n"
        );
        assert_eq!(
            parse_checksum_file(&content, "craft-windows-x64.zip"),
            Some(hash.to_string())
        );
        assert_eq!(parse_checksum_file(hash, "any.zip"), Some(hash.to_string()));
    }

    #[test]
    fn verify_sha256_accepts_valid_and_rejects_tampered_file() {
        let tmp = TempDir::new().expect("tmp");
        let file = tmp.path().join("payload.bin");
        fs::write(&file, b"hello stancraft").expect("write");
        let actual = compute_sha256_hex(&file).expect("hash");

        let ok = verify_sha256(&file, &actual).expect("valid hash should pass");
        assert_eq!(ok, actual);

        let err = verify_sha256(
            &file,
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        )
        .expect_err("tampered hash must fail");
        assert!(matches!(err, CoreError::VerificationFailed(_)));
    }

    #[test]
    fn extract_zip_safely_rejects_path_traversal_entries() {
        let tmp = TempDir::new().expect("tmp");
        let zip_path = tmp.path().join("evil.zip");
        let dest_dir = tmp.path().join("extract");

        {
            let file = fs::File::create(&zip_path).expect("create zip");
            let mut writer = ZipWriter::new(file);
            writer
                .start_file("../../evil.dll", SimpleFileOptions::default())
                .expect("start file");
            writer.write_all(b"malicious").expect("write");
            writer.finish().expect("finish");
        }

        let err = extract_zip_safely(&zip_path, &dest_dir).expect_err("must block zip-slip");
        assert!(matches!(err, CoreError::SecurityViolation(_)));
        assert!(!tmp.path().join("evil.dll").exists());
    }

    #[test]
    fn semver_comparison_detects_newer_release_with_v_prefix() {
        assert!(is_newer_version("0.7.0", "v0.8.0"));
        assert!(is_newer_version("v0.7.0", "0.7.1"));
        assert!(!is_newer_version("0.7.0", "v0.7.0"));
        assert!(!is_newer_version("0.8.0", "0.7.9"));
    }

    #[test]
    fn sanitize_asset_filename_blocks_traversal_and_staging_preserves_existing_dir() {
        assert_eq!(
            sanitize_asset_filename("craft-win-x64.zip").expect("valid name"),
            "craft-win-x64.zip"
        );
        assert!(sanitize_asset_filename("../../evil.exe").is_err());
        assert!(sanitize_asset_filename("sub/dir/app.zip").is_err());

        let tmp = TempDir::new().expect("tmp");
        let existing_dir = tmp.path().join("apps").join("demo");
        fs::create_dir_all(&existing_dir).expect("mkdir");
        fs::write(existing_dir.join("good.exe"), b"original-good").expect("write");

        let bad_zip = tmp.path().join("corrupt.zip");
        fs::write(&bad_zip, b"not-a-real-zip").expect("write bad zip");
        assert!(install_zip_atomically(&bad_zip, &existing_dir).is_err());
        assert_eq!(
            fs::read(existing_dir.join("good.exe")).expect("existing preserved"),
            b"original-good"
        );
    }
}
