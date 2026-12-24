use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

use crate::error::StorageError;

/// Current settings JSON schema version (versioned separately from the SQLite profile DB).
pub const SETTINGS_SCHEMA_VERSION: u32 = 2;

/// Persistent browser settings stored in `settings.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BrowserSettings {
    pub schema_version: u32,
    pub search_engine_id: String,
    pub first_run_complete: bool,
    pub home_url: String,
    pub tab_bar_position: String,
    pub theme: String,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            search_engine_id: "duckduckgo".to_owned(),
            first_run_complete: false,
            home_url: "sylphid://newtab".to_owned(),
            tab_bar_position: "top".to_owned(),
            theme: "midnight".to_owned(),
        }
    }
}

/// Loads `settings.json` from `dir`, migrating older schema versions if necessary.
pub fn load_settings(dir: &Path) -> Result<BrowserSettings, StorageError> {
    let path = dir.join("settings.json");
    if !path.exists() {
        return Ok(BrowserSettings::default());
    }

    let raw = fs::read_to_string(&path)?;
    let mut value: serde_json::Value = serde_json::from_str(&raw)?;
    let version = value
        .get("schema_version")
        .and_then(|v| v.as_u64())
        .unwrap_or(1) as u32;

    if version > SETTINGS_SCHEMA_VERSION {
        return Err(StorageError::UnsupportedVersion {
            kind: "settings",
            found: version,
            max_supported: SETTINGS_SCHEMA_VERSION,
        });
    }

    let migrated = migrate_settings_value(&mut value, version)?;
    let settings: BrowserSettings = serde_json::from_value(value)?;
    if migrated {
        save_settings(dir, &settings)?;
    }
    Ok(settings)
}

/// Saves `settings.json` atomically to `dir`.
pub fn save_settings(dir: &Path, settings: &BrowserSettings) -> Result<(), StorageError> {
    fs::create_dir_all(dir)?;
    let mut to_save = settings.clone();
    to_save.schema_version = SETTINGS_SCHEMA_VERSION;
    let json = serde_json::to_string_pretty(&to_save)?;
    let tmp = dir.join("settings.json.tmp");
    let target = dir.join("settings.json");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, &target)?;
    Ok(())
}

fn migrate_settings_value(
    value: &mut serde_json::Value,
    from_version: u32,
) -> Result<bool, StorageError> {
    let Some(obj) = value.as_object_mut() else {
        return Ok(false);
    };

    let mut changed = false;
    if from_version < 2 {
        // v1 -> v2: rename legacy `tab_position` to `tab_bar_position` and ensure `theme` exists.
        if let Some(legacy_pos) = obj.remove("tab_position") {
            obj.entry("tab_bar_position").or_insert(legacy_pos);
        }
        obj.entry("theme")
            .or_insert_with(|| serde_json::Value::String("midnight".to_owned()));
        obj.insert(
            "schema_version".to_owned(),
            serde_json::Value::Number(SETTINGS_SCHEMA_VERSION.into()),
        );
        changed = true;
    }

    Ok(changed)
}
