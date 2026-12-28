//! What the app remembers between sessions, in the user's data folder.
use crate::{APP_NAME, settings::Settings};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

/// What was open when the app was last used.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Workspace {
    pub(crate) file: Option<PathBuf>,
    /// Text files, in the order of their tabs.
    pub(crate) texts: Vec<PathBuf>,
    pub(crate) layout: Layout,
}

/// Which panes are shown, and how large they are.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Layout {
    pub(crate) sidebar: bool,
    pub(crate) details: bool,
    pub(crate) log: bool,
    pub(crate) sidebar_width: f32,
    pub(crate) details_width: f32,
    pub(crate) log_height: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            sidebar: true,
            details: false,
            log: false,
            sidebar_width: 250.0,
            details_width: 290.0,
            log_height: 180.0,
        }
    }
}

pub(crate) struct Storage {
    directory: PathBuf,
}

impl Storage {
    pub(crate) fn new(directory: PathBuf) -> Self {
        Self { directory }
    }

    /// The place for this platform; None without a home directory.
    pub(crate) fn for_user() -> Option<Self> {
        let from = |name: &str| {
            env::var_os(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
        };
        let directory = if cfg!(target_os = "macos") {
            from("HOME")?
                .join("Library/Application Support")
                .join(APP_NAME)
        } else if cfg!(target_os = "windows") {
            from("APPDATA")?.join(APP_NAME)
        } else {
            from("XDG_DATA_HOME")
                .or_else(|| Some(from("HOME")?.join(".local/share")))?
                .join(env!("CARGO_PKG_NAME"))
        };
        Some(Self::new(directory))
    }

    pub(crate) fn workspace(&self) -> Workspace {
        self.load("workspace.json").unwrap_or_default()
    }

    pub(crate) fn settings(&self) -> Settings {
        self.load("settings.json").unwrap_or_default()
    }

    /// None if there is nothing usable, such as on the first start.
    fn load<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        let text = fs::read_to_string(self.directory.join(name)).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub(crate) fn save_workspace(&self, workspace: &Workspace) -> Result<(), String> {
        self.save("workspace.json", workspace)
    }

    pub(crate) fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        self.save("settings.json", settings)
    }

    fn save(&self, name: &str, value: &impl Serialize) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
        starter_core::save_private(&self.directory.join(name), &bytes)
            .map_err(|error| error.to_string())
    }
}

/// Stays valid when the app is next started from another folder.
pub(crate) fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::ThemeChoice;

    #[test]
    fn settings_survive_and_damaged_ones_fall_back() {
        let directory = tempfile::tempdir().unwrap();
        let storage = Storage::new(directory.path().join("new"));
        assert_eq!(storage.settings(), Settings::default());
        let mut settings = Settings::default();
        settings.appearance.theme = ThemeChoice::HighContrast;
        storage.save_settings(&settings).unwrap();
        assert_eq!(storage.settings(), settings);

        let file = directory.path().join("new/settings.json");
        // Written by an older version, which had fewer settings.
        fs::write(&file, r#"{"appearance": {"theme": "light"}}"#).unwrap();
        assert_eq!(storage.settings().appearance.theme, ThemeChoice::Light);
        assert!(storage.settings().reopen);
        fs::write(&file, "{").unwrap();
        assert_eq!(storage.settings(), Settings::default());
    }
}
