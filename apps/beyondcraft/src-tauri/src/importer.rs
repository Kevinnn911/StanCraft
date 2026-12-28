// File: apps/beyondcraft/src-tauri/src/importer.rs

use crate::storage::BrowserDb;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use stancraft_core::error::{CoreError, CoreResult};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetectedBrowserProfile {
    pub browser_name: String,
    pub bookmarks_path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedBookmarkNode {
    pub title: String,
    pub url: Option<String>,
    pub children: Vec<ImportedBookmarkNode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportSummary {
    pub folders_imported: usize,
    pub bookmarks_imported: usize,
}

pub fn detect_local_browsers() -> Vec<DetectedBrowserProfile> {
    let mut found = Vec::new();
    let Ok(local_app_data) = std::env::var("LOCALAPPDATA") else {
        return found;
    };
    let base = PathBuf::from(local_app_data);
    let candidates = [
        ("Google Chrome", base.join("Google/Chrome/User Data/Default/Bookmarks")),
        ("Microsoft Edge", base.join("Microsoft/Edge/User Data/Default/Bookmarks")),
        ("Brave Browser", base.join("BraveSoftware/Brave-Browser/User Data/Default/Bookmarks")),
        ("Vivaldi", base.join("Vivaldi/User Data/Default/Bookmarks")),
    ];
    for (name, path) in candidates {
        if path.exists() && path.is_file() {
            found.push(DetectedBrowserProfile {
                browser_name: name.to_string(),
                bookmarks_path: path,
            });
        }
    }
    found
}

fn parse_chromium_node(val: &Value) -> Option<ImportedBookmarkNode> {
    let kind = val.get("type")?.as_str()?;
    let title = val
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Untitled")
        .trim()
        .to_string();

    if kind == "url" {
        let url = val.get("url")?.as_str()?.trim().to_string();
        return Some(ImportedBookmarkNode {
            title,
            url: Some(url),
            children: Vec::new(),
        });
    }

    if kind == "folder" {
        let children = val
            .get("children")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(parse_chromium_node).collect())
            .unwrap_or_default();
        return Some(ImportedBookmarkNode {
            title,
            url: None,
            children,
        });
    }

    None
}

pub fn parse_chromium_bookmarks_json(raw_json: &str) -> CoreResult<Vec<ImportedBookmarkNode>> {
    let root: Value = serde_json::from_str(raw_json)?;
    let roots = root
        .get("roots")
        .and_then(Value::as_object)
        .ok_or_else(|| CoreError::InvalidInput("Missing 'roots' in Chromium Bookmarks JSON".to_string()))?;

    let mut nodes = Vec::new();
    for key in ["bookmark_bar", "other", "synced"] {
        if let Some(section) = roots.get(key) {
            if let Some(parsed) = parse_chromium_node(section) {
                if !parsed.children.is_empty() {
                    nodes.push(parsed);
                }
            }
        }
    }
    Ok(nodes)
}

fn decode_html_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&#x27;", "'")
}

fn extract_tag_text(line: &str, open_end: usize, close_tag: &str) -> Option<String> {
    let rest = &line[open_end..];
    let lower = rest.to_ascii_lowercase();
    let end = lower.find(&close_tag.to_ascii_lowercase())?;
    Some(decode_html_entities(rest[..end].trim()))
}

fn extract_href(tag_slice: &str) -> Option<String> {
    let lower = tag_slice.to_ascii_lowercase();
    let pos = lower.find("href=")?;
    let after = &tag_slice[pos + 5..];
    let quote = after.chars().next()?;
    if quote == '"' || quote == '\'' {
        let inner = &after[1..];
        let end = inner.find(quote)?;
        Some(decode_html_entities(inner[..end].trim()))
    } else {
        let end = after.find(|c: char| c.is_whitespace() || c == '>').unwrap_or(after.len());
        Some(decode_html_entities(after[..end].trim()))
    }
}

fn find_anchor_start(lower_line: &str) -> Option<usize> {
    let mut offset = 0usize;
    while let Some(pos) = lower_line[offset..].find("<a") {
        let abs = offset + pos;
        let next = lower_line[abs + 2..].chars().next();
        if matches!(next, Some(c) if c.is_whitespace()) {
            return Some(abs);
        }
        offset = abs + 2;
    }
    None
}

pub fn parse_netscape_html_bookmarks(raw_html: &str) -> CoreResult<Vec<ImportedBookmarkNode>> {
    let mut stack: Vec<ImportedBookmarkNode> = vec![ImportedBookmarkNode {
        title: "__root__".to_string(),
        url: None,
        children: Vec::new(),
    }];
    let mut pending_folder: Option<String> = None;

    for raw_line in raw_html.lines() {
        let line = raw_line.trim();
        let lower = line.to_ascii_lowercase();

        if lower.contains("<dl") {
            if let Some(folder_name) = pending_folder.take() {
                stack.push(ImportedBookmarkNode {
                    title: folder_name,
                    url: None,
                    children: Vec::new(),
                });
            }
        }

        if let Some(h3_start) = lower.find("<h3") {
            if let Some(gt) = line[h3_start..].find('>') {
                if let Some(name) = extract_tag_text(line, h3_start + gt + 1, "</h3>") {
                    pending_folder = Some(name);
                }
            }
        }

        if let Some(a_start) = find_anchor_start(&lower) {
            if let Some(gt) = line[a_start..].find('>') {
                let open_tag = &line[a_start..a_start + gt + 1];
                if let (Some(href), Some(title)) = (
                    extract_href(open_tag),
                    extract_tag_text(line, a_start + gt + 1, "</a>"),
                ) {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(ImportedBookmarkNode {
                            title,
                            url: Some(href),
                            children: Vec::new(),
                        });
                    }
                }
            }
        }

        if lower.contains("</dl>") && stack.len() > 1 {
            if let Some(completed) = stack.pop() {
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(completed);
                }
            }
        }
    }

    while stack.len() > 1 {
        if let Some(completed) = stack.pop() {
            if let Some(parent) = stack.last_mut() {
                parent.children.push(completed);
            }
        }
    }

    Ok(stack.pop().map(|r| r.children).unwrap_or_default())
}

fn collect_bookmark_rows_recursive(
    nodes: &[ImportedBookmarkNode],
    parent_id: Option<&str>,
    on_toolbar: bool,
    out: &mut Vec<crate::storage::Bookmark>,
    summary: &mut ImportSummary,
) {
    let now = chrono::Utc::now().to_rfc3339();
    for node in nodes {
        let id = uuid::Uuid::new_v4().to_string();
        if let Some(url) = &node.url {
            out.push(crate::storage::Bookmark {
                id,
                parent_id: parent_id.map(ToOwned::to_owned),
                title: node.title.trim().to_string(),
                url: Some(url.trim().to_string()),
                favicon_url: None,
                is_folder: false,
                on_toolbar,
                created_at: now.clone(),
            });
            summary.bookmarks_imported += 1;
        } else {
            out.push(crate::storage::Bookmark {
                id: id.clone(),
                parent_id: parent_id.map(ToOwned::to_owned),
                title: node.title.trim().to_string(),
                url: None,
                favicon_url: None,
                is_folder: true,
                on_toolbar,
                created_at: now.clone(),
            });
            summary.folders_imported += 1;
            let child_toolbar = on_toolbar || node.title.eq_ignore_ascii_case("Bookmarks Bar");
            collect_bookmark_rows_recursive(&node.children, Some(&id), child_toolbar, out, summary);
        }
    }
}

pub fn import_bookmarks_from_file(db: &BrowserDb, file_path: &Path) -> CoreResult<ImportSummary> {
    if !file_path.exists() {
        return Err(CoreError::NotFound(format!(
            "Bookmark file not found: {}",
            file_path.display()
        )));
    }
    let content = fs::read_to_string(file_path)?;
    let trimmed = content.trim_start();
    let nodes = if trimmed.starts_with('{') {
        parse_chromium_bookmarks_json(&content)?
    } else {
        parse_netscape_html_bookmarks(&content)?
    };

    let mut summary = ImportSummary {
        folders_imported: 0,
        bookmarks_imported: 0,
    };
    let mut rows = Vec::new();
    collect_bookmark_rows_recursive(&nodes, None, false, &mut rows, &mut summary);
    db.add_bookmarks_batch(&rows)?;
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn importer_parses_chrome_json_and_netscape_html_preserving_folders() {
        let chrome_json = r#"{
            "roots": {
                "bookmark_bar": {
                    "type": "folder",
                    "name": "Bookmarks Bar",
                    "children": [
                        { "type": "url", "name": "Google", "url": "https://www.google.com/" },
                        {
                            "type": "folder",
                            "name": "Rust",
                            "children": [
                                { "type": "url", "name": "Crates", "url": "https://crates.io/" }
                            ]
                        }
                    ]
                }
            }
        }"#;
        let nodes = parse_chromium_bookmarks_json(chrome_json).expect("parse chrome");
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].title, "Bookmarks Bar");
        assert_eq!(nodes[0].children.len(), 2);
        assert_eq!(
            nodes[0].children[1].children[0].url.as_deref(),
            Some("https://crates.io/")
        );

        let html = r#"<!DOCTYPE NETSCAPE-Bookmark-file-1>
        <DL><p>
            <DT><H3>Work &amp; Dev</H3>
            <DL><p>
                <DT><A HREF="https://github.com/search?q=a&amp;b=1">GitHub&#39;s Search</A>
                <DT><A	HREF="https://docs.rs">Docs.rs</A>
            </DL><p>
        </DL><p>"#;
        let html_nodes = parse_netscape_html_bookmarks(html).expect("parse html");
        assert_eq!(html_nodes.len(), 1);
        assert_eq!(html_nodes[0].title, "Work & Dev");
        assert_eq!(html_nodes[0].children.len(), 2);
        assert_eq!(
            html_nodes[0].children[0].url.as_deref(),
            Some("https://github.com/search?q=a&b=1")
        );
        assert_eq!(html_nodes[0].children[0].title, "GitHub's Search");
        assert_eq!(
            html_nodes[0].children[1].url.as_deref(),
            Some("https://docs.rs")
        );
    }
}
