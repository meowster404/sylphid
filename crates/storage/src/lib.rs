pub mod channel;
pub mod db;
pub mod error;
pub mod settings;

pub use channel::{ReleaseChannel, default_data_dir, profile_dir};
pub use db::{
    BookmarkRecord, DownloadRecord, HistoryRecord, PROFILE_DB_SCHEMA_VERSION, ProfileStore,
};
pub use error::StorageError;
pub use settings::{BrowserSettings, SETTINGS_SCHEMA_VERSION, load_settings, save_settings};
