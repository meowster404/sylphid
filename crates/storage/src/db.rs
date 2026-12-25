use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::error::StorageError;

/// Current SQLite profile database schema version (`PRAGMA user_version`).
pub const PROFILE_DB_SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryRecord {
    pub id: String,
    pub title: String,
    pub url: String,
    pub visited_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkRecord {
    pub id: String,
    pub title: String,
    pub url: String,
    pub folder: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadRecord {
    pub id: String,
    pub filename: String,
    pub url: String,
    pub received_bytes: i64,
    pub total_bytes: Option<i64>,
    pub status: String,
    pub started_at: i64,
}

/// SQLite-backed profile database with integer `PRAGMA user_version` migrations.
pub struct ProfileStore {
    conn: Connection,
}

impl ProfileStore {
    /// Opens (or creates) `profile.db` inside `profile_dir` and runs pending migrations.
    pub fn open(profile_dir: &Path) -> Result<Self, StorageError> {
        std::fs::create_dir_all(profile_dir)?;
        let db_path = profile_dir.join("profile.db");
        let conn = Connection::open(db_path)?;
        Self::from_connection(conn)
    }

    /// Opens an in-memory profile database (used for Private Mode or tests).
    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        Self::from_connection(conn)
    }

    fn from_connection(conn: Connection) -> Result<Self, StorageError> {
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let mut store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    /// Returns the current integer schema version (`PRAGMA user_version`).
    pub fn schema_version(&self) -> Result<u32, StorageError> {
        let version: u32 = self
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))?;
        Ok(version)
    }

    fn migrate(&mut self) -> Result<(), StorageError> {
        let current = self.schema_version()?;
        if current > PROFILE_DB_SCHEMA_VERSION {
            return Err(StorageError::UnsupportedVersion {
                kind: "profile_db",
                found: current,
                max_supported: PROFILE_DB_SCHEMA_VERSION,
            });
        }

        if current < 1 {
            self.conn.execute_batch(
                "
                BEGIN;
                CREATE TABLE IF NOT EXISTS history (
                    id TEXT PRIMARY KEY,
                    title TEXT NOT NULL,
                    url TEXT NOT NULL,
                    visited_at INTEGER NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_history_visited_at ON history(visited_at DESC);

                CREATE TABLE IF NOT EXISTS bookmarks (
                    id TEXT PRIMARY KEY,
                    title TEXT NOT NULL,
                    url TEXT NOT NULL,
                    folder TEXT NOT NULL DEFAULT 'General',
                    created_at INTEGER NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_bookmarks_url ON bookmarks(url);

                CREATE TABLE IF NOT EXISTS downloads (
                    id TEXT PRIMARY KEY,
                    filename TEXT NOT NULL,
                    url TEXT NOT NULL,
                    received_bytes INTEGER NOT NULL DEFAULT 0,
                    total_bytes INTEGER,
                    status TEXT NOT NULL,
                    started_at INTEGER NOT NULL
                );
                PRAGMA user_version = 1;
                COMMIT;
                ",
            )?;
        }

        if current < 2 {
            self.conn.execute_batch(
                "
                BEGIN;
                CREATE TABLE IF NOT EXISTS kv_state (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL,
                    updated_at INTEGER NOT NULL
                );
                PRAGMA user_version = 2;
                COMMIT;
                ",
            )?;
        }

        Ok(())
    }

    pub fn add_history(&self, item: &HistoryRecord) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO history (id, title, url, visited_at) VALUES (?1, ?2, ?3, ?4)",
            params![item.id, item.title, item.url, item.visited_at],
        )?;
        Ok(())
    }

    pub fn list_history(&self, limit: usize) -> Result<Vec<HistoryRecord>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, url, visited_at FROM history ORDER BY visited_at DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(HistoryRecord {
                id: row.get(0)?,
                title: row.get(1)?,
                url: row.get(2)?,
                visited_at: row.get(3)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn clear_history(&self) -> Result<(), StorageError> {
        self.conn.execute("DELETE FROM history", [])?;
        Ok(())
    }

    pub fn delete_history_entry(&self, id: &str) -> Result<(), StorageError> {
        self.conn
            .execute("DELETE FROM history WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn upsert_bookmark(&self, item: &BookmarkRecord) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO bookmarks (id, title, url, folder, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![item.id, item.title, item.url, item.folder, item.created_at],
        )?;
        Ok(())
    }

    pub fn delete_bookmark_by_url(&self, url: &str) -> Result<(), StorageError> {
        self.conn
            .execute("DELETE FROM bookmarks WHERE url = ?1", params![url])?;
        Ok(())
    }

    pub fn list_bookmarks(&self) -> Result<Vec<BookmarkRecord>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, url, folder, created_at FROM bookmarks ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(BookmarkRecord {
                id: row.get(0)?,
                title: row.get(1)?,
                url: row.get(2)?,
                folder: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn upsert_download(&self, item: &DownloadRecord) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO downloads (id, filename, url, received_bytes, total_bytes, status, started_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                item.id,
                item.filename,
                item.url,
                item.received_bytes,
                item.total_bytes,
                item.status,
                item.started_at
            ],
        )?;
        Ok(())
    }

    pub fn list_downloads(&self) -> Result<Vec<DownloadRecord>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, filename, url, received_bytes, total_bytes, status, started_at FROM downloads ORDER BY started_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(DownloadRecord {
                id: row.get(0)?,
                filename: row.get(1)?,
                url: row.get(2)?,
                received_bytes: row.get(3)?,
                total_bytes: row.get(4)?,
                status: row.get(5)?,
                started_at: row.get(6)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn set_kv(&self, key: &str, value: &str, updated_at: i64) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO kv_state (key, value, updated_at) VALUES (?1, ?2, ?3)",
            params![key, value, updated_at],
        )?;
        Ok(())
    }

    pub fn get_kv(&self, key: &str) -> Result<Option<String>, StorageError> {
        self.conn
            .query_row(
                "SELECT value FROM kv_state WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(Into::into)
    }
}
