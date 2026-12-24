use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use storage::{
    BookmarkRecord, HistoryRecord, PROFILE_DB_SCHEMA_VERSION, ProfileStore, ReleaseChannel,
    SETTINGS_SCHEMA_VERSION, StorageError, load_settings, profile_dir, save_settings,
};

fn temp_dir(label: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sylphid-{label}-{nanos}"));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn migrates_v1_profile_db_fixture_to_current_version() {
    let dir = temp_dir("db-v1");
    let db_path = dir.join("profile.db");

    // Seed an old v1 fixture database with existing history & bookmark rows.
    {
        let conn = Connection::open(&db_path).expect("open fixture db");
        conn.execute_batch(
            "
            CREATE TABLE history (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                url TEXT NOT NULL,
                visited_at INTEGER NOT NULL
            );
            CREATE TABLE bookmarks (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                url TEXT NOT NULL,
                folder TEXT NOT NULL DEFAULT 'General',
                created_at INTEGER NOT NULL
            );
            CREATE TABLE downloads (
                id TEXT PRIMARY KEY,
                filename TEXT NOT NULL,
                url TEXT NOT NULL,
                received_bytes INTEGER NOT NULL DEFAULT 0,
                total_bytes INTEGER,
                status TEXT NOT NULL,
                started_at INTEGER NOT NULL
            );
            INSERT INTO history (id, title, url, visited_at)
            VALUES ('h-1', 'Example', 'https://example.com', 1700000000);
            INSERT INTO bookmarks (id, title, url, folder, created_at)
            VALUES ('b-1', 'Docs', 'https://docs.rs', 'Dev', 1700000001);
            PRAGMA user_version = 1;
            ",
        )
        .expect("seed v1 fixture");
    }

    let store = ProfileStore::open(&dir).expect("open and migrate v1 profile db");
    assert_eq!(
        store.schema_version().expect("schema_version"),
        PROFILE_DB_SCHEMA_VERSION
    );

    let history = store.list_history(10).expect("list_history");
    assert_eq!(
        history,
        vec![HistoryRecord {
            id: "h-1".to_owned(),
            title: "Example".to_owned(),
            url: "https://example.com".to_owned(),
            visited_at: 1700000000,
        }]
    );

    let bookmarks = store.list_bookmarks().expect("list_bookmarks");
    assert_eq!(
        bookmarks,
        vec![BookmarkRecord {
            id: "b-1".to_owned(),
            title: "Docs".to_owned(),
            url: "https://docs.rs".to_owned(),
            folder: "Dev".to_owned(),
            created_at: 1700000001,
        }]
    );

    store
        .set_kv("ui_state", "{\"ok\":true}", 1700000002)
        .expect("set_kv");
    assert_eq!(
        store.get_kv("ui_state").expect("get_kv").as_deref(),
        Some("{\"ok\":true}")
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn rejects_future_profile_db_version() {
    let dir = temp_dir("db-future");
    let db_path = dir.join("profile.db");
    {
        let conn = Connection::open(&db_path).expect("open future db");
        conn.pragma_update(None, "user_version", 999)
            .expect("set future user_version");
    }

    let err = match ProfileStore::open(&dir) {
        Ok(_) => panic!("future schema should be rejected"),
        Err(err) => err,
    };
    assert!(matches!(
        err,
        StorageError::UnsupportedVersion {
            kind: "profile_db",
            found: 999,
            ..
        }
    ));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn migrates_v1_settings_fixture_separately_from_db() {
    let dir = temp_dir("settings-v1");
    let fixture = include_str!("fixtures/settings_v1.json");
    fs::write(dir.join("settings.json"), fixture).expect("write settings_v1 fixture");

    let settings = load_settings(&dir).expect("load and migrate v1 settings");
    assert_eq!(settings.schema_version, SETTINGS_SCHEMA_VERSION);
    assert_eq!(settings.search_engine_id, "brave");
    assert!(settings.first_run_complete);
    assert_eq!(settings.home_url, "https://sylphid.dev");
    assert_eq!(settings.tab_bar_position, "left");
    assert_eq!(settings.theme, "midnight");

    // Re-save and reload to verify round-trip.
    save_settings(&dir, &settings).expect("save migrated settings");
    let reloaded = load_settings(&dir).expect("reload settings");
    assert_eq!(reloaded, settings);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn nightly_channel_uses_separate_profile_folder() {
    let base_stable =
        std::path::Path::new("C:\\AppData").join(ReleaseChannel::Stable.app_dir_name());
    let base_nightly =
        std::path::Path::new("C:\\AppData").join(ReleaseChannel::Nightly.app_dir_name());
    assert_ne!(base_stable, base_nightly);
    assert_ne!(
        profile_dir(&base_stable, "default"),
        profile_dir(&base_nightly, "default")
    );
}
