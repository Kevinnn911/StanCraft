// File: crates/stancraft-core/src/webview_dll.rs

use crate::error::{CoreError, CoreResult};
use std::fs;
use std::path::{Path, PathBuf};

const LOADER_FILENAME: &str = "WebView2Loader.dll";

/// Recursively searches the provided roots for an x64 `WebView2Loader.dll`.
/// Prefers paths whose immediate parent directory is `x64` (case-insensitive)
/// and ignores `x86` and `arm64` variants.
pub fn find_webview2_loader_dll(search_roots: &[PathBuf]) -> Option<PathBuf> {
    let mut fallback: Option<PathBuf> = None;

    for root in search_roots {
        if !root.exists() {
            continue;
        }
        let mut stack = vec![root.clone()];
        while let Some(dir) = stack.pop() {
            let entries = match fs::read_dir(&dir) {
                Ok(read_dir) => read_dir,
                Err(_) => continue,
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                let matches_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.eq_ignore_ascii_case(LOADER_FILENAME))
                    .unwrap_or(false);
                if !matches_name {
                    continue;
                }

                let parent_name = path
                    .parent()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();

                if parent_name == "x64" || parent_name == "amd64" {
                    return Some(path);
                }
                if parent_name != "x86" && parent_name != "arm64" && fallback.is_none() {
                    fallback = Some(path);
                }
            }
        }
    }

    fallback
}

/// Copies the located x64 `WebView2Loader.dll` into `dest_dir/WebView2Loader.dll`.
pub fn copy_webview2_loader_to(search_roots: &[PathBuf], dest_dir: &Path) -> CoreResult<PathBuf> {
    let source = find_webview2_loader_dll(search_roots).ok_or_else(|| {
        CoreError::NotFound(format!(
            "Could not locate x64 {LOADER_FILENAME} in search roots: {search_roots:?}"
        ))
    })?;

    fs::create_dir_all(dest_dir)?;
    let dest = dest_dir.join(LOADER_FILENAME);
    if source != dest {
        fs::copy(&source, &dest)?;
    }
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::CoreError;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn finds_and_copies_x64_webview2_loader_dll() {
        let tmp = TempDir::new().expect("tempdir");
        let x86_dir = tmp.path().join("build/webview2-com-sys-aaa/out/x86");
        let x64_dir = tmp.path().join("build/webview2-com-sys-aaa/out/x64");
        fs::create_dir_all(&x86_dir).expect("mkdir x86");
        fs::create_dir_all(&x64_dir).expect("mkdir x64");
        fs::write(x86_dir.join("WebView2Loader.dll"), b"x86-binary").expect("write x86");
        fs::write(x64_dir.join("WebView2Loader.dll"), b"x64-binary").expect("write x64");

        let found = find_webview2_loader_dll(&[tmp.path().to_path_buf()]);
        assert_eq!(found, Some(x64_dir.join("WebView2Loader.dll")));

        let dest = tmp.path().join("bin");
        let copied = copy_webview2_loader_to(&[tmp.path().to_path_buf()], &dest)
            .expect("copy should succeed");
        assert_eq!(copied, dest.join("WebView2Loader.dll"));
        assert_eq!(fs::read(&copied).expect("read"), b"x64-binary");
    }

    #[test]
    fn returns_error_when_dll_missing() {
        let tmp = TempDir::new().expect("tempdir");
        let dest = tmp.path().join("bin");
        let err = copy_webview2_loader_to(&[tmp.path().to_path_buf()], &dest)
            .expect_err("should fail when missing");
        assert!(matches!(err, CoreError::NotFound(_)));
    }
}
