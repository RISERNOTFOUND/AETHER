use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: i64,
    pub title: String,
    pub url: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub title: String,
    pub url: String,
    pub visited_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadEntry {
    pub id: i64,
    pub filename: String,
    pub url: String,
    pub save_path: String,
    pub status: String,
    pub created_at: String,
}

fn escape_like(q: &str) -> String {
    let mut out = String::with_capacity(q.len());
    for c in q.chars() {
        if matches!(c, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PocketItem {
    pub url: String,
    pub title: String,
    pub note: String,
    pub folder: String,
    pub is_read: bool,
    pub saved_at: String,
}

pub struct StorageManager {
    conn: Connection,
}

impl StorageManager {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS pocket (
                url TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                note TEXT NOT NULL DEFAULT '',
                folder TEXT NOT NULL DEFAULT '',
                is_read INTEGER NOT NULL DEFAULT 0,
                saved_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS bookmarks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                url TEXT NOT NULL UNIQUE,
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                url TEXT NOT NULL,
                visited_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS downloads (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                filename TEXT NOT NULL,
                url TEXT NOT NULL,
                save_path TEXT NOT NULL,
                status TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            ",
        )?;
        let _ = conn.execute("ALTER TABLE history ADD COLUMN max_scope INTEGER NOT NULL DEFAULT 0", []);
        let storage = Self { conn };
        // A download that was still running when the app last exited can never finish.
        storage.conn.execute(
            "UPDATE downloads SET status = 'interrupted' WHERE status = 'in_progress'",
            [],
        )?;
        Ok(storage)
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let mut stmt = self.conn.prepare("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query(params![key])?;
        match rows.next()? {
            Some(row) => Ok(Some(row.get(0)?)),
            None => Ok(None),
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn list_settings_with_prefix(&self, prefix: &str) -> Result<Vec<(String, String)>> {
        let like = format!("{}%", prefix.chars().filter(|c| !matches!(c, '%' | '_')).collect::<String>());
        let mut stmt = self
            .conn
            .prepare("SELECT key, value FROM settings WHERE key LIKE ?1 ORDER BY key")?;
        let rows = stmt.query_map(params![like], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    pub fn delete_settings(&self, keys: &[&str], prefix: &str) -> Result<()> {
        let like = format!("{}%", prefix.chars().filter(|c| !matches!(c, '%' | '_')).collect::<String>());
        self.conn.execute("DELETE FROM settings WHERE key LIKE ?1", params![like])?;
        for k in keys {
            self.conn.execute("DELETE FROM settings WHERE key = ?1", params![k])?;
        }
        Ok(())
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.conn
            .query_row("SELECT 1 FROM bookmarks WHERE url = ?1", params![url], |_| Ok(()))
            .is_ok()
    }

    pub fn get_download(&self, id: i64) -> Result<Option<DownloadEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, filename, url, save_path, status, created_at FROM downloads WHERE id = ?1",
        )?;
        let mut rows = stmt.query(params![id])?;
        match rows.next()? {
            Some(row) => Ok(Some(DownloadEntry {
                id: row.get(0)?,
                filename: row.get(1)?,
                url: row.get(2)?,
                save_path: row.get(3)?,
                status: row.get(4)?,
                created_at: row.get(5)?,
            })),
            None => Ok(None),
        }
    }

    pub fn clear_downloads(&self) -> Result<()> {
        self.conn.execute("DELETE FROM downloads WHERE status != 'in_progress'", [])?;
        Ok(())
    }

    /// Case-insensitive substring match on title or URL, newest first, one row per URL.
    pub fn search_history(&self, query: &str, limit: usize) -> Result<Vec<HistoryEntry>> {
        let like = format!("%{}%", escape_like(query));
        let mut stmt = self.conn.prepare(
            "SELECT MAX(id), title, url, MAX(visited_at) FROM history
             WHERE url LIKE ?1 ESCAPE '\\' OR title LIKE ?1 ESCAPE '\\'
             GROUP BY url ORDER BY MAX(id) DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![like, limit as i64], |row| {
            Ok(HistoryEntry {
                id: row.get(0)?,
                title: row.get(1)?,
                url: row.get(2)?,
                visited_at: row.get(3)?,
            })
        })?;
        rows.collect()
    }

    pub fn search_bookmarks(&self, query: &str, limit: usize) -> Result<Vec<Bookmark>> {
        let like = format!("%{}%", escape_like(query));
        let mut stmt = self.conn.prepare(
            "SELECT id, title, url, created_at FROM bookmarks
             WHERE url LIKE ?1 ESCAPE '\\' OR title LIKE ?1 ESCAPE '\\'
             ORDER BY id DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![like, limit as i64], |row| {
            Ok(Bookmark {
                id: row.get(0)?,
                title: row.get(1)?,
                url: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;
        rows.collect()
    }

    /// Most visited pages (by number of recorded visits), for the New Tab shortcuts.
    pub fn top_sites(&self, limit: usize) -> Result<Vec<HistoryEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT MAX(id), title, url, MAX(visited_at) FROM history
             GROUP BY url ORDER BY COUNT(*) DESC, MAX(id) DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(HistoryEntry {
                id: row.get(0)?,
                title: row.get(1)?,
                url: row.get(2)?,
                visited_at: row.get(3)?,
            })
        })?;
        rows.collect()
    }

    pub fn last_history_url(&self) -> Result<Option<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT url FROM history ORDER BY id DESC LIMIT 1")?;
        let mut rows = stmt.query([])?;
        match rows.next()? {
            Some(row) => Ok(Some(row.get(0)?)),
            None => Ok(None),
        }
    }

    /// Updates the title of the most recent history row for `url`
    /// (page titles usually arrive after the load-finished event).
    pub fn update_history_title(&self, url: &str, title: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE history SET title = ?1
             WHERE id = (SELECT MAX(id) FROM history WHERE url = ?2)",
            params![title, url],
        )?;
        Ok(())
    }

    /// Marks the newest in-progress download of `url` as finished or failed.
    pub fn finish_download(&self, url: &str, save_path: Option<&str>, success: bool) -> Result<()> {
        let status = if success { "completed" } else { "failed" };
        self.conn.execute(
            "UPDATE downloads
             SET status = ?1, save_path = COALESCE(?2, save_path)
             WHERE id = (SELECT MAX(id) FROM downloads WHERE url = ?3 AND status = 'in_progress')",
            params![status, save_path, url],
        )?;
        Ok(())
    }

    /// Saving a page twice keeps its note, folder and read state.
    pub fn pocket_save(&self, title: &str, url: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO pocket (url, title, saved_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(url) DO UPDATE SET title = excluded.title",
            params![url, title, chrono::Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn pocket_update(&self, url: &str, note: &str, folder: &str, is_read: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE pocket SET note = ?2, folder = ?3, is_read = ?4 WHERE url = ?1",
            params![url, note, folder, is_read],
        )?;
        Ok(())
    }

    pub fn pocket_remove(&self, url: &str) -> Result<()> {
        self.conn.execute("DELETE FROM pocket WHERE url = ?1", params![url])?;
        Ok(())
    }

    pub fn pocket_list(&self) -> Result<Vec<PocketItem>> {
        let mut q = self.conn.prepare(
            "SELECT url, title, note, folder, is_read, saved_at FROM pocket ORDER BY saved_at DESC",
        )?;
        let rows = q.query_map([], |r| {
            Ok(PocketItem { url: r.get(0)?, title: r.get(1)?, note: r.get(2)?, folder: r.get(3)?, is_read: r.get(4)?, saved_at: r.get(5)? })
        })?;
        rows.collect()
    }

    pub fn add_bookmark(&self, title: &str, url: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT OR REPLACE INTO bookmarks (title, url, created_at) VALUES (?1, ?2, ?3)",
            params![title, url, now],
        )?;
        Ok(())
    }

    pub fn remove_bookmark(&self, url: &str) -> Result<()> {
        self.conn.execute("DELETE FROM bookmarks WHERE url = ?1", params![url])?;
        Ok(())
    }

    pub fn list_bookmarks(&self) -> Result<Vec<Bookmark>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, title, url, created_at FROM bookmarks ORDER BY id DESC")?;
        let rows = stmt.query_map([], |row| {
            Ok(Bookmark {
                id: row.get(0)?,
                title: row.get(1)?,
                url: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;
        rows.collect()
    }

    pub fn add_history(&self, title: &str, url: &str) -> Result<()> {
        self.add_history_scoped(title, url, false)
    }

    pub fn add_history_scoped(&self, title: &str, url: &str, max_scope: bool) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO history (title, url, visited_at, max_scope) VALUES (?1, ?2, ?3, ?4)",
            params![title, url, now, max_scope as i64],
        )?;
        Ok(())
    }

    pub fn clear_max_history(&self) -> Result<()> {
        self.conn.execute("DELETE FROM history WHERE max_scope = 1", [])?;
        Ok(())
    }

    pub fn list_history(&self, limit: usize) -> Result<Vec<HistoryEntry>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, title, url, visited_at FROM history ORDER BY id DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(HistoryEntry {
                id: row.get(0)?,
                title: row.get(1)?,
                url: row.get(2)?,
                visited_at: row.get(3)?,
            })
        })?;
        rows.collect()
    }

    pub fn clear_history(&self) -> Result<()> {
        self.conn.execute("DELETE FROM history", [])?;
        Ok(())
    }

    pub fn add_download(&self, filename: &str, url: &str, save_path: &str, status: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO downloads (filename, url, save_path, status, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![filename, url, save_path, status, now],
        )?;
        Ok(())
    }

    pub fn list_downloads(&self) -> Result<Vec<DownloadEntry>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, filename, url, save_path, status, created_at FROM downloads ORDER BY id DESC")?;
        let rows = stmt.query_map([], |row| {
            Ok(DownloadEntry {
                id: row.get(0)?,
                filename: row.get(1)?,
                url: row.get(2)?,
                save_path: row.get(3)?,
                status: row.get(4)?,
                created_at: row.get(5)?,
            })
        })?;
        rows.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip_and_overwrite() {
        let s = StorageManager::open(":memory:").unwrap();
        assert_eq!(s.get_setting("theme").unwrap(), None);
        s.set_setting("theme", "oled").unwrap();
        s.set_setting("theme", "light").unwrap();
        assert_eq!(s.get_setting("theme").unwrap().as_deref(), Some("light"));
    }

    #[test]
    fn history_title_update_targets_latest_row() {
        let s = StorageManager::open(":memory:").unwrap();
        s.add_history("https://a/", "https://a/").unwrap();
        s.add_history("https://a/", "https://a/").unwrap();
        s.update_history_title("https://a/", "Page A").unwrap();
        let h = s.list_history(10).unwrap();
        assert_eq!(h[0].title, "Page A");
        assert_eq!(h[1].title, "https://a/");
        assert_eq!(s.last_history_url().unwrap().as_deref(), Some("https://a/"));
    }

    #[test]
    fn download_lifecycle() {
        let s = StorageManager::open(":memory:").unwrap();
        s.add_download("f.zip", "https://x/f.zip", "C:/f.zip", "in_progress").unwrap();
        s.finish_download("https://x/f.zip", Some("C:/f (1).zip"), true).unwrap();
        let d = s.list_downloads().unwrap();
        assert_eq!(d[0].status, "completed");
        assert_eq!(d[0].save_path, "C:/f (1).zip");
    }

    #[test]
    fn suggestions_and_top_sites() {
        let s = StorageManager::open(":memory:").unwrap();
        for _ in 0..3 {
            s.add_history("Rust Lang", "https://rust-lang.org/").unwrap();
        }
        s.add_history("Example", "https://example.com/").unwrap();
        s.add_history("100% legit_site", "https://legit.example/").unwrap();
        s.add_bookmark("Rust docs", "https://doc.rust-lang.org/").unwrap();
        let h = s.search_history("rust", 10).unwrap();
        assert_eq!(h.len(), 1, "one row per url");
        assert_eq!(s.search_history("100%", 10).unwrap().len(), 1, "percent is literal");
        assert_eq!(s.search_history("%", 10).unwrap().len(), 1, "wildcards are escaped");
        assert_eq!(s.search_bookmarks("DOC", 10).unwrap().len(), 1);
        assert_eq!(s.top_sites(1).unwrap()[0].url, "https://rust-lang.org/");
        assert!(s.is_bookmarked("https://doc.rust-lang.org/"));
        assert!(!s.is_bookmarked("https://nope/"));
    }

    #[test]
    fn settings_prefix_listing_and_delete() {
        let s = StorageManager::open(":memory:").unwrap();
        s.set_setting("ui.a", "1").unwrap();
        s.set_setting("ui.b", "2").unwrap();
        s.set_setting("theme", "oled").unwrap();
        assert_eq!(s.list_settings_with_prefix("ui.").unwrap().len(), 2);
        s.delete_settings(&["theme"], "ui.").unwrap();
        assert!(s.list_settings_with_prefix("").unwrap().is_empty());
    }
}
