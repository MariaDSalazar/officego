use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf};

const FOLDER_VARIABLE: &str = "APPDATA";
const FOLDER: &str = "OfficeGo";
const FILE: &str = "settings.json";
pub const THEMES: [&str; 3] = ["system", "light", "dark"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub theme: String,
    pub language: Option<String>,
    pub check_updates_on_start: bool,
    pub skipped_update: Option<String>,
    pub window: Option<Placement>,
}

/// Where the window was, in screen pixels, and its last unmaximized size, in logical ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { theme: THEMES[0].to_string(), language: None, check_updates_on_start: true, skipped_update: None, window: None }
    }
}

fn file() -> Option<PathBuf> {
    env::var_os(FOLDER_VARIABLE).map(|folder| PathBuf::from(folder).join(FOLDER).join(FILE))
}

impl Settings {
    pub fn load() -> Settings {
        file().and_then(|path| fs::read_to_string(path).ok()).and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let Some(path) = file() else { return Ok(()) };
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(path, serde_json::to_string_pretty(self)?)
    }

    pub fn next_theme(&self) -> String {
        let index = THEMES.iter().position(|theme| *theme == self.theme).unwrap_or(0);
        THEMES[(index + 1) % THEMES.len()].to_string()
    }
}
