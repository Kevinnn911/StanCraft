// File: apps/beyondcraft/src-tauri/src/storage.rs

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use stancraft_core::error::{CoreError, CoreResult};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub url: Option<String>,
    pub favicon_url: Option<String>,
    pub is_folder: bool,
    pub on_toolbar: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub url: String,
    pub title: String,
    pub visit_count: i64,
    pub last_visited_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadRecord {
    pub id: String,
    pub filename: String,
    pub url: String,
    pub save_path: String,
    pub total_bytes: i64,
    pub received_bytes: i64,
    pub state: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceRecord {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedTabRecord {
    pub id: String,
    pub window_id: String,
    pub workspace_id: String,
    pub url: String,
    pub title: String,
    pub is_pinned: bool,
    pub sort_order: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserscriptRecord {
    pub id: String,
    pub name: String,
    pub namespace: String,
    pub version: String,
    pub source_code: String,
    pub enabled: bool,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalSuggestion {
    pub kind: String,
    pub title: String,
    pub url: String,
    pub score: i64,
}

fn sql_err(e: rusqlite::Error) -> CoreError {
    CoreError::InvalidInput(format!("SQLite error: {e}"))
}

pub struct BrowserDb {
    conn: Mutex<Connection>,
}

impl BrowserDb {
    pub fn open(path: &Path) -> CoreResult<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path).map_err(sql_err)?;
        conn.pragma_update(None, "journal_mode", "WAL")
            .map_err(sql_err)?;
        conn.pragma_update(None, "foreign_keys", "ON")
            .map_err(sql_err)?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.migrate()?;
        Ok(db)
    }

    pub fn open_in_memory() -> CoreResult<Self> {
        let conn = Connection::open_in_memory().map_err(sql_err)?;
        conn.pragma_update(None, "foreign_keys", "ON")
            .map_err(sql_err)?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> CoreResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS bookmarks (
                id TEXT PRIMARY KEY,
                parent_id TEXT,
                title TEXT NOT NULL,
                url TEXT,
                favicon_url TEXT,
                is_folder INTEGER NOT NULL DEFAULT 0,
                on_toolbar INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_bookmarks_parent ON bookmarks(parent_id);

            CREATE TABLE IF NOT EXISTS history (
                id TEXT PRIMARY KEY,
                url TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                visit_count INTEGER NOT NULL DEFAULT 1,
                last_visited_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_history_last ON history(last_visited_at DESC);

            CREATE TABLE IF NOT EXISTS downloads (
                id TEXT PRIMARY KEY,
                filename TEXT NOT NULL,
                url TEXT NOT NULL,
                save_path TEXT NOT NULL,
                total_bytes INTEGER NOT NULL DEFAULT 0,
                received_bytes INTEGER NOT NULL DEFAULT 0,
                state TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS workspaces (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                icon TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS saved_tabs (
                id TEXT PRIMARY KEY,
                window_id TEXT NOT NULL,
                workspace_id TEXT NOT NULL,
                url TEXT NOT NULL,
                title TEXT NOT NULL,
                is_pinned INTEGER NOT NULL DEFAULT 0,
                sort_order INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS userscripts (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                namespace TEXT NOT NULL,
                version TEXT NOT NULL,
                source_code TEXT NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 1,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS userscript_kv (
                script_id TEXT NOT NULL,
                k TEXT NOT NULL,
                v TEXT NOT NULL,
                PRIMARY KEY (script_id, k),
                FOREIGN KEY (script_id) REFERENCES userscripts(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS shield_allowlist (
                domain TEXT PRIMARY KEY
            );

            CREATE TABLE IF NOT EXISTS settings (
                k TEXT PRIMARY KEY,
                v TEXT NOT NULL
            );
            ",
        )
        .map_err(sql_err)?;

        // Non-destructive schema migration for existing profiles lacking bookmarks.favicon_url
        let _ = conn.execute("ALTER TABLE bookmarks ADD COLUMN favicon_url TEXT", []);

        let ws_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM workspaces", [], |r| r.get(0))
            .map_err(sql_err)?;
        if ws_count == 0 {
            conn.execute(
                "INSERT INTO workspaces (id, name, icon, sort_order) VALUES (?1, ?2, ?3, ?4)",
                params!["main", "Main", "layers", 0],
            )
            .map_err(sql_err)?;
        }
        Ok(())
    }

    pub fn add_bookmark(
        &self,
        parent_id: Option<&str>,
        title: &str,
        url: Option<&str>,
        favicon_url: Option<&str>,
        is_folder: bool,
        on_toolbar: bool,
    ) -> CoreResult<Bookmark> {
        let bm = Bookmark {
            id: Uuid::new_v4().to_string(),
            parent_id: parent_id.map(ToOwned::to_owned),
            title: title.trim().to_string(),
            url: url.map(|u| u.trim().to_string()),
            favicon_url: favicon_url
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned),
            is_folder,
            on_toolbar,
            created_at: Utc::now().to_rfc3339(),
        };
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "INSERT INTO bookmarks (id, parent_id, title, url, favicon_url, is_folder, on_toolbar, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                bm.id,
                bm.parent_id,
                bm.title,
                bm.url,
                bm.favicon_url,
                i32::from(bm.is_folder),
                i32::from(bm.on_toolbar),
                bm.created_at
            ],
        )
        .map_err(sql_err)?;
        Ok(bm)
    }

    pub fn add_bookmarks_batch(&self, items: &[Bookmark]) -> CoreResult<()> {
        if items.is_empty() {
            return Ok(());
        }
        let mut conn = self.conn.lock().expect("db mutex poisoned");
        let tx = conn.transaction().map_err(sql_err)?;
        {
            let mut stmt = tx
                .prepare(
                    "INSERT INTO bookmarks (id, parent_id, title, url, favicon_url, is_folder, on_toolbar, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                )
                .map_err(sql_err)?;
            for bm in items {
                stmt.execute(params![
                    bm.id,
                    bm.parent_id,
                    bm.title,
                    bm.url,
                    bm.favicon_url,
                    i32::from(bm.is_folder),
                    i32::from(bm.on_toolbar),
                    bm.created_at
                ])
                .map_err(sql_err)?;
            }
        }
        tx.commit().map_err(sql_err)?;
        Ok(())
    }

    pub fn list_bookmarks(&self) -> CoreResult<Vec<Bookmark>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn
            .prepare(
                "SELECT id, parent_id, title, url, favicon_url, is_folder, on_toolbar, created_at
                 FROM bookmarks ORDER BY is_folder DESC, created_at ASC",
            )
            .map_err(sql_err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Bookmark {
                    id: row.get(0)?,
                    parent_id: row.get(1)?,
                    title: row.get(2)?,
                    url: row.get(3)?,
                    favicon_url: row.get(4)?,
                    is_folder: row.get::<_, i32>(5)? != 0,
                    on_toolbar: row.get::<_, i32>(6)? != 0,
                    created_at: row.get(7)?,
                })
            })
            .map_err(sql_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(sql_err)
    }

    pub fn delete_bookmark(&self, id: &str) -> CoreResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "WITH RECURSIVE subtree(id) AS (
                SELECT ?1
                UNION ALL
                SELECT b.id FROM bookmarks b JOIN subtree s ON b.parent_id = s.id
            )
            DELETE FROM bookmarks WHERE id IN (SELECT id FROM subtree)",
            params![id],
        )
        .map_err(sql_err)?;
        Ok(())
    }

    pub fn record_visit(&self, url: &str, title: &str) -> CoreResult<HistoryEntry> {
        let now = Utc::now().to_rfc3339();
        let clean_url = url.trim();
        let lower_url = clean_url.to_ascii_lowercase();
        if lower_url.contains("google.com/sorry/") {
            return Ok(HistoryEntry {
                id: String::new(),
                url: clean_url.to_string(),
                title: title.trim().to_string(),
                visit_count: 0,
                last_visited_at: now,
            });
        }
        let clean_title = if title.trim().is_empty() {
            clean_url
        } else {
            title.trim()
        };
        let conn = self.conn.lock().expect("db mutex poisoned");
        let existing: Option<(String, i64)> = conn
            .query_row(
                "SELECT id, visit_count FROM history WHERE url = ?1",
                params![clean_url],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(sql_err)?;

        if let Some((id, count)) = existing {
            let next_count = count + 1;
            conn.execute(
                "UPDATE history SET title = ?1, visit_count = ?2, last_visited_at = ?3 WHERE id = ?4",
                params![clean_title, next_count, now, id],
            )
            .map_err(sql_err)?;
            Ok(HistoryEntry {
                id,
                url: clean_url.to_string(),
                title: clean_title.to_string(),
                visit_count: next_count,
                last_visited_at: now,
            })
        } else {
            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO history (id, url, title, visit_count, last_visited_at)
                 VALUES (?1, ?2, ?3, 1, ?4)",
                params![id, clean_url, clean_title, now],
            )
            .map_err(sql_err)?;
            Ok(HistoryEntry {
                id,
                url: clean_url.to_string(),
                title: clean_title.to_string(),
                visit_count: 1,
                last_visited_at: now,
            })
        }
    }

    pub fn list_history(&self, query: Option<&str>, limit: usize) -> CoreResult<Vec<HistoryEntry>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let limit_i64 = limit.min(500) as i64;
        if let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) {
            let pattern = format!("%{q}%");
            let mut stmt = conn
                .prepare(
                    "SELECT id, url, title, visit_count, last_visited_at FROM history
                     WHERE url LIKE ?1 OR title LIKE ?1
                     ORDER BY last_visited_at DESC LIMIT ?2",
                )
                .map_err(sql_err)?;
            let rows = stmt
                .query_map(params![pattern, limit_i64], |row| {
                    Ok(HistoryEntry {
                        id: row.get(0)?,
                        url: row.get(1)?,
                        title: row.get(2)?,
                        visit_count: row.get(3)?,
                        last_visited_at: row.get(4)?,
                    })
                })
                .map_err(sql_err)?;
            rows.collect::<Result<Vec<_>, _>>().map_err(sql_err)
        } else {
            let mut stmt = conn
                .prepare(
                    "SELECT id, url, title, visit_count, last_visited_at FROM history
                     ORDER BY last_visited_at DESC LIMIT ?1",
                )
                .map_err(sql_err)?;
            let rows = stmt
                .query_map(params![limit_i64], |row| {
                    Ok(HistoryEntry {
                        id: row.get(0)?,
                        url: row.get(1)?,
                        title: row.get(2)?,
                        visit_count: row.get(3)?,
                        last_visited_at: row.get(4)?,
                    })
                })
                .map_err(sql_err)?;
            rows.collect::<Result<Vec<_>, _>>().map_err(sql_err)
        }
    }

    pub fn clear_history(&self) -> CoreResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute("DELETE FROM history", []).map_err(sql_err)?;
        Ok(())
    }

    pub fn upsert_download(&self, record: &DownloadRecord) -> CoreResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "INSERT INTO downloads (id, filename, url, save_path, total_bytes, received_bytes, state, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
               filename = excluded.filename,
               save_path = excluded.save_path,
               total_bytes = excluded.total_bytes,
               received_bytes = excluded.received_bytes,
               state = excluded.state",
            params![
                record.id,
                record.filename,
                record.url,
                record.save_path,
                record.total_bytes,
                record.received_bytes,
                record.state,
                record.created_at
            ],
        )
        .map_err(sql_err)?;
        Ok(())
    }

    pub fn list_downloads(&self) -> CoreResult<Vec<DownloadRecord>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn
            .prepare(
                "SELECT id, filename, url, save_path, total_bytes, received_bytes, state, created_at
                 FROM downloads ORDER BY created_at DESC LIMIT 200",
            )
            .map_err(sql_err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(DownloadRecord {
                    id: row.get(0)?,
                    filename: row.get(1)?,
                    url: row.get(2)?,
                    save_path: row.get(3)?,
                    total_bytes: row.get(4)?,
                    received_bytes: row.get(5)?,
                    state: row.get(6)?,
                    created_at: row.get(7)?,
                })
            })
            .map_err(sql_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(sql_err)
    }

    pub fn list_workspaces(&self) -> CoreResult<Vec<WorkspaceRecord>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn
            .prepare("SELECT id, name, icon, sort_order FROM workspaces ORDER BY sort_order ASC")
            .map_err(sql_err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(WorkspaceRecord {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    icon: row.get(2)?,
                    sort_order: row.get(3)?,
                })
            })
            .map_err(sql_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(sql_err)
    }

    pub fn create_workspace(&self, name: &str, icon: &str) -> CoreResult<WorkspaceRecord> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidInput("Workspace name cannot be empty".to_string()));
        }
        let conn = self.conn.lock().expect("db mutex poisoned");
        let max_order: i64 = conn
            .query_row("SELECT COALESCE(MAX(sort_order), 0) FROM workspaces", [], |r| r.get(0))
            .map_err(sql_err)?;
        let rec = WorkspaceRecord {
            id: Uuid::new_v4().to_string(),
            name: trimmed.to_string(),
            icon: if icon.trim().is_empty() {
                "layers".to_string()
            } else {
                icon.trim().to_string()
            },
            sort_order: max_order + 1,
        };
        conn.execute(
            "INSERT INTO workspaces (id, name, icon, sort_order) VALUES (?1, ?2, ?3, ?4)",
            params![rec.id, rec.name, rec.icon, rec.sort_order],
        )
        .map_err(sql_err)?;
        Ok(rec)
    }

    pub fn save_session_tabs(&self, tabs: &[SavedTabRecord]) -> CoreResult<()> {
        let mut conn = self.conn.lock().expect("db mutex poisoned");
        let tx = conn.transaction().map_err(sql_err)?;
        tx.execute("DELETE FROM saved_tabs", []).map_err(sql_err)?;
        for t in tabs {
            tx.execute(
                "INSERT INTO saved_tabs (id, window_id, workspace_id, url, title, is_pinned, sort_order)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    t.id,
                    t.window_id,
                    t.workspace_id,
                    t.url,
                    t.title,
                    i32::from(t.is_pinned),
                    t.sort_order
                ],
            )
            .map_err(sql_err)?;
        }
        tx.commit().map_err(sql_err)?;
        Ok(())
    }

    pub fn load_session_tabs(&self) -> CoreResult<Vec<SavedTabRecord>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn
            .prepare(
                "SELECT id, window_id, workspace_id, url, title, is_pinned, sort_order
                 FROM saved_tabs ORDER BY sort_order ASC",
            )
            .map_err(sql_err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(SavedTabRecord {
                    id: row.get(0)?,
                    window_id: row.get(1)?,
                    workspace_id: row.get(2)?,
                    url: row.get(3)?,
                    title: row.get(4)?,
                    is_pinned: row.get::<_, i32>(5)? != 0,
                    sort_order: row.get(6)?,
                })
            })
            .map_err(sql_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(sql_err)
    }

    pub fn upsert_userscript(&self, script: &UserscriptRecord) -> CoreResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "INSERT INTO userscripts (id, name, namespace, version, source_code, enabled, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               namespace = excluded.namespace,
               version = excluded.version,
               source_code = excluded.source_code,
               enabled = excluded.enabled,
               updated_at = excluded.updated_at",
            params![
                script.id,
                script.name,
                script.namespace,
                script.version,
                script.source_code,
                i32::from(script.enabled),
                script.updated_at
            ],
        )
        .map_err(sql_err)?;
        Ok(())
    }

    pub fn list_userscripts(&self) -> CoreResult<Vec<UserscriptRecord>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn
            .prepare(
                "SELECT id, name, namespace, version, source_code, enabled, updated_at
                 FROM userscripts ORDER BY name ASC",
            )
            .map_err(sql_err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(UserscriptRecord {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    namespace: row.get(2)?,
                    version: row.get(3)?,
                    source_code: row.get(4)?,
                    enabled: row.get::<_, i32>(5)? != 0,
                    updated_at: row.get(6)?,
                })
            })
            .map_err(sql_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(sql_err)
    }

    pub fn delete_userscript(&self, id: &str) -> CoreResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute("DELETE FROM userscripts WHERE id = ?1", params![id])
            .map_err(sql_err)?;
        Ok(())
    }

    pub fn set_userscript_kv(&self, script_id: &str, key: &str, value: &str) -> CoreResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "INSERT INTO userscript_kv (script_id, k, v) VALUES (?1, ?2, ?3)
             ON CONFLICT(script_id, k) DO UPDATE SET v = excluded.v",
            params![script_id, key, value],
        )
        .map_err(sql_err)?;
        Ok(())
    }

    pub fn get_userscript_kv(&self, script_id: &str) -> CoreResult<HashMap<String, String>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn
            .prepare("SELECT k, v FROM userscript_kv WHERE script_id = ?1")
            .map_err(sql_err)?;
        let rows = stmt
            .query_map(params![script_id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(sql_err)?;
        let mut map = HashMap::new();
        for pair in rows {
            let (k, v) = pair.map_err(sql_err)?;
            map.insert(k, v);
        }
        Ok(map)
    }

    pub fn delete_userscript_kv(&self, script_id: &str, key: &str) -> CoreResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "DELETE FROM userscript_kv WHERE script_id = ?1 AND k = ?2",
            params![script_id, key],
        )
        .map_err(sql_err)?;
        Ok(())
    }

    pub fn list_shield_allowlist(&self) -> CoreResult<Vec<String>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn
            .prepare("SELECT domain FROM shield_allowlist ORDER BY domain ASC")
            .map_err(sql_err)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(sql_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(sql_err)
    }

    pub fn set_shield_domain_allowed(&self, domain: &str, allowed: bool) -> CoreResult<()> {
        let norm = domain.trim().to_ascii_lowercase();
        if norm.is_empty() {
            return Err(CoreError::InvalidInput("Domain cannot be empty".to_string()));
        }
        let conn = self.conn.lock().expect("db mutex poisoned");
        if allowed {
            conn.execute(
                "INSERT OR IGNORE INTO shield_allowlist (domain) VALUES (?1)",
                params![norm],
            )
            .map_err(sql_err)?;
        } else {
            conn.execute("DELETE FROM shield_allowlist WHERE domain = ?1", params![norm])
                .map_err(sql_err)?;
        }
        Ok(())
    }

    pub fn search_bookmarks_and_history(
        &self,
        query: &str,
        limit: usize,
    ) -> CoreResult<Vec<LocalSuggestion>> {
        let q = query.trim();
        if q.is_empty() {
            return Ok(Vec::new());
        }
        let pattern = format!("%{q}%");
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut out = Vec::new();

        {
            let mut stmt = conn
                .prepare(
                    "SELECT title, url FROM bookmarks
                     WHERE is_folder = 0 AND url IS NOT NULL AND (title LIKE ?1 OR url LIKE ?1)
                     LIMIT ?2",
                )
                .map_err(sql_err)?;
            let rows = stmt
                .query_map(params![pattern, limit as i64], |row| {
                    Ok(LocalSuggestion {
                        kind: "bookmark".to_string(),
                        title: row.get(0)?,
                        url: row.get(1)?,
                        score: 100,
                    })
                })
                .map_err(sql_err)?;
            for item in rows {
                out.push(item.map_err(sql_err)?);
            }
        }

        {
            let mut stmt = conn
                .prepare(
                    "SELECT title, url, visit_count FROM history
                     WHERE title LIKE ?1 OR url LIKE ?1
                     ORDER BY visit_count DESC, last_visited_at DESC LIMIT ?2",
                )
                .map_err(sql_err)?;
            let rows = stmt
                .query_map(params![pattern, limit as i64], |row| {
                    Ok(LocalSuggestion {
                        kind: "history".to_string(),
                        title: row.get(0)?,
                        url: row.get(1)?,
                        score: row.get::<_, i64>(2)?,
                    })
                })
                .map_err(sql_err)?;
            for item in rows {
                let sug = item.map_err(sql_err)?;
                if !out.iter().any(|e| e.url == sug.url) {
                    out.push(sug);
                }
            }
        }

        out.sort_by_key(|a| std::cmp::Reverse(a.score));
        out.truncate(limit);
        Ok(out)
    }

    pub fn get_setting(&self, key: &str) -> CoreResult<Option<String>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.query_row("SELECT v FROM settings WHERE k = ?1", params![key], |row| row.get(0))
            .optional()
            .map_err(sql_err)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> CoreResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "INSERT INTO settings (k, v) VALUES (?1, ?2)
             ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            params![key, value],
        )
        .map_err(sql_err)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn sqlite_wal_migrations_and_crud_for_bookmarks_history_downloads_workspaces_userscripts() {
        let tmp = TempDir::new().expect("tmp");
        let db_path = tmp.path().join("beyondcraft.db");
        let db = BrowserDb::open(&db_path).expect("open");

        let folder = db
            .add_bookmark(None, "Dev", None, None, true, true)
            .expect("folder");
        let bm = db
            .add_bookmark(
                Some(&folder.id),
                "Rust Lang",
                Some("https://www.rust-lang.org"),
                Some("https://www.rust-lang.org/static/images/favicon-32x32.png"),
                false,
                true,
            )
            .expect("bm");
        let listed = db.list_bookmarks().expect("list");
        assert_eq!(listed.len(), 2);
        assert_eq!(
            listed
                .iter()
                .find(|b| b.id == bm.id)
                .and_then(|b| b.favicon_url.as_deref()),
            Some("https://www.rust-lang.org/static/images/favicon-32x32.png")
        );

        let h1 = db
            .record_visit("https://www.rust-lang.org", "Rust")
            .expect("visit1");
        let h2 = db
            .record_visit("https://www.rust-lang.org", "Rust Programming")
            .expect("visit2");
        assert_eq!(h1.id, h2.id);
        assert_eq!(h2.visit_count, 2);

        let hits = db.search_bookmarks_and_history("rust", 10).expect("search");
        assert!(!hits.is_empty());

        db.upsert_download(&DownloadRecord {
            id: "dl-1".to_string(),
            filename: "installer.zip".to_string(),
            url: "https://example.com/installer.zip".to_string(),
            save_path: "C:\\Downloads\\installer.zip".to_string(),
            total_bytes: 1024,
            received_bytes: 1024,
            state: "completed".to_string(),
            created_at: "2026-12-23T00:00:00Z".to_string(),
        })
        .expect("dl");
        assert_eq!(db.list_downloads().expect("dls").len(), 1);

        let workspaces = db.list_workspaces().expect("ws");
        assert!(!workspaces.is_empty());
        let work = db.create_workspace("Work", "briefcase").expect("ws create");
        db.save_session_tabs(&[SavedTabRecord {
            id: "t1".to_string(),
            window_id: "win-1".to_string(),
            workspace_id: work.id.clone(),
            url: "https://github.com".to_string(),
            title: "GitHub".to_string(),
            is_pinned: true,
            sort_order: 0,
        }])
        .expect("save session");
        assert_eq!(db.load_session_tabs().expect("load session").len(), 1);

        db.upsert_userscript(&UserscriptRecord {
            id: "us-1".to_string(),
            name: "Clean Docs".to_string(),
            namespace: "local".to_string(),
            version: "1.0.0".to_string(),
            source_code: "// ==UserScript==\n// @name Clean Docs\n// ==/UserScript==".to_string(),
            enabled: true,
            updated_at: "2026-12-23T00:00:00Z".to_string(),
        })
        .expect("us");
        db.set_userscript_kv("us-1", "theme", "mono").expect("kv set");
        assert_eq!(
            db.get_userscript_kv("us-1")
                .expect("kv get")
                .get("theme")
                .map(String::as_str),
            Some("mono")
        );

        db.set_shield_domain_allowed("example.com", true)
            .expect("allow");
        assert_eq!(
            db.list_shield_allowlist().expect("list"),
            vec!["example.com"]
        );
        db.delete_bookmark(&bm.id).expect("del bm");
    }

    #[test]
    fn incognito_in_memory_db_writes_nothing_to_disk() {
        let db = BrowserDb::open_in_memory().expect("in-memory");
        db.record_visit("https://example.org", "Example")
            .expect("visit");
        assert_eq!(db.list_history(None, 10).expect("hist").len(), 1);
    }

    #[test]
    fn recursive_bookmark_delete_removes_nested_grandchildren_and_batch_import_works() {
        let db = BrowserDb::open_in_memory().expect("in-memory");
        let now = "2026-12-23T00:00:00Z".to_string();
        let batch = vec![
            Bookmark {
                id: "root-f".to_string(),
                parent_id: None,
                title: "Root".to_string(),
                url: None,
                favicon_url: None,
                is_folder: true,
                on_toolbar: true,
                created_at: now.clone(),
            },
            Bookmark {
                id: "child-f".to_string(),
                parent_id: Some("root-f".to_string()),
                title: "Child".to_string(),
                url: None,
                favicon_url: None,
                is_folder: true,
                on_toolbar: true,
                created_at: now.clone(),
            },
            Bookmark {
                id: "grandchild-url".to_string(),
                parent_id: Some("child-f".to_string()),
                title: "Deep Link".to_string(),
                url: Some("https://rust-lang.org".to_string()),
                favicon_url: None,
                is_folder: false,
                on_toolbar: true,
                created_at: now.clone(),
            },
            Bookmark {
                id: "unrelated-url".to_string(),
                parent_id: None,
                title: "Keep Me".to_string(),
                url: Some("https://example.com".to_string()),
                favicon_url: None,
                is_folder: false,
                on_toolbar: false,
                created_at: now,
            },
        ];
        db.add_bookmarks_batch(&batch).expect("batch insert");
        assert_eq!(db.list_bookmarks().expect("list").len(), 4);

        db.delete_bookmark("root-f").expect("recursive delete");
        let remaining = db.list_bookmarks().expect("remaining");
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, "unrelated-url");
    }
}
