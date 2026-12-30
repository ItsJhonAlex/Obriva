//! Whether the user lets assistants in. Off unless `settings.json` says so.

use std::fs;
use std::path::Path;

use taskflow_store::obriva_db_path;

const SETTINGS_FILE: &str = "settings.json";

/// Reads `mcp_access` from the text of `settings.json`. The app uses it too, so
/// both always agree.
pub fn is_allowed_by(settings_json: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(settings_json.trim_start_matches('\u{feff}'))
        .is_ok_and(|settings| settings["mcp_access"] == true)
}

/// Does not need the instance lock: it only reads the settings.
pub(crate) fn is_allowed(root: &Path) -> bool {
    fs::read_to_string(obriva_db_path(root).with_file_name(SETTINGS_FILE))
        .is_ok_and(|settings| is_allowed_by(&settings))
}
