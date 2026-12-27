//! Persistent editor settings stored as JSON in the user's profile.
//!
//! rustypad never stores document contents here. Only presentation preferences
//! (appearance mode, local theme and word wrap) are kept. Appearance defaults
//! to following RustyFiles' `look.json`; a local theme is an explicit override
//! the user turns on from the Settings menu.
//!
//! Settings live in `%APPDATA%\rustypad\settings.json` on Windows, outside the
//! versioned add-on folder so updates and removals never touch them. An earlier
//! 0.1.0 build stored the file in `%APPDATA%\RustyPad\settings.json`; it is
//! read once as a fallback and left untouched. `RUSTYPAD_CONFIG_DIR` redirects
//! settings (and recovery snapshots) to an isolated folder for tests.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Environment variable that overrides the settings directory (for tests).
pub const CONFIG_DIR_ENV: &str = "RUSTYPAD_CONFIG_DIR";

/// Theme preference selected by the user.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeSetting {
    /// Follow the Windows light/dark setting.
    #[default]
    System,
    /// Always use the light palette.
    Light,
    /// Always use the dark palette.
    Dark,
    /// Always use the opaque Black theme.
    Black,
}

impl ThemeSetting {
    /// Parses a case-insensitive theme name.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "system" => Some(Self::System),
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            "black" => Some(Self::Black),
            _ => None,
        }
    }
}

/// Where the appearance comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppearanceMode {
    /// Follow RustyFiles' `look.json` when present, system when standalone.
    #[default]
    FollowRustyFiles,
    /// Use rustypad's own built-in theme instead of RustyFiles' theme.
    Local,
}

/// User preferences that survive restarts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Follow RustyFiles' look, or use the local theme override.
    pub appearance: AppearanceMode,
    /// Local theme override, used only when `appearance` is `Local`.
    pub theme: ThemeSetting,
    /// Soft-wrap long lines in the editor.
    pub word_wrap: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            appearance: AppearanceMode::FollowRustyFiles,
            theme: ThemeSetting::System,
            word_wrap: true,
        }
    }
}

impl Settings {
    /// Reads settings from `path`. A missing, unreadable, or malformed file
    /// falls back to defaults field by field. A legacy 0.1.0 file (`theme`,
    /// `word_wrap` only) keeps its word wrap and local theme value but does
    /// not switch appearance away from Follow RustyFiles: an old System/Light/
    /// Dark choice must never block synchronization with RustyFiles.
    pub fn load_from(path: &Path) -> Self {
        let Ok(bytes) = fs::read(path) else {
            return Self::default();
        };
        Self::parse_json(&bytes)
    }

    /// Parses settings JSON leniently.
    pub fn parse_json(bytes: &[u8]) -> Self {
        let mut settings = Self::default();
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes) else {
            return settings;
        };
        let Some(object) = value.as_object() else {
            return settings;
        };
        if let Some(word_wrap) = object.get("word_wrap").and_then(|v| v.as_bool()) {
            settings.word_wrap = word_wrap;
        }
        if let Some(theme) = object
            .get("theme")
            .and_then(|v| v.as_str())
            .and_then(ThemeSetting::parse)
        {
            settings.theme = theme;
        }
        if let Some(appearance) = object.get("appearance").and_then(|v| v.as_str()) {
            settings.appearance = match appearance.trim().to_ascii_lowercase().as_str() {
                "local" => AppearanceMode::Local,
                // "follow_rustyfiles", unknown future values and typos all
                // stay on the safe default of following RustyFiles.
                _ => AppearanceMode::FollowRustyFiles,
            };
        }
        settings
    }

    /// Writes settings to `path` atomically through a sibling temporary file.
    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        let Some(parent) = path.parent() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "settings path has no folder",
            ));
        };
        fs::create_dir_all(parent)?;
        let json = serde_json::to_vec_pretty(self)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let temp = path.with_extension(format!("json.{}.tmp", std::process::id()));
        fs::write(&temp, json)?;
        if let Err(error) = fs::rename(&temp, path) {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        Ok(())
    }

    /// The override directory from `RUSTYPAD_CONFIG_DIR`, if set.
    pub fn config_override() -> Option<PathBuf> {
        std::env::var_os(CONFIG_DIR_ENV)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    }

    /// Default settings path: `%APPDATA%\rustypad\settings.json` on Windows;
    /// `$XDG_CONFIG_HOME/rustypad/settings.json` or
    /// `~/.config/rustypad/settings.json` elsewhere. `RUSTYPAD_CONFIG_DIR`
    /// redirects it to `<dir>\settings.json`.
    pub fn default_path() -> Option<PathBuf> {
        let override_dir = Self::config_override();
        #[cfg(windows)]
        {
            let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
            settings_path_in(override_dir.as_deref(), appdata.as_deref())
        }
        #[cfg(not(windows))]
        {
            let xdg = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
            let home = std::env::var_os("HOME").map(PathBuf::from);
            settings_path_in(override_dir.as_deref(), xdg.as_deref(), home.as_deref())
        }
    }

    /// Path of the 0.1.0 settings file, read only as a fallback.
    pub fn legacy_path() -> Option<PathBuf> {
        #[cfg(windows)]
        {
            let appdata = std::env::var_os("APPDATA").filter(|v| !v.is_empty())?;
            Some(
                PathBuf::from(appdata)
                    .join("RustyPad")
                    .join("settings.json"),
            )
        }
        #[cfg(not(windows))]
        {
            // The non-Windows path did not change; there is no separate legacy file.
            None
        }
    }

    /// Loads settings from the default location (with legacy fallback), or
    /// returns defaults. An explicit `RUSTYPAD_CONFIG_DIR` never reads the
    /// user's real profile.
    pub fn load() -> Self {
        if let Some(dir) = Self::config_override() {
            return Self::load_from(&dir.join("settings.json"));
        }
        let Some(path) = Self::default_path() else {
            return Self::default();
        };
        if path.exists() {
            return Self::load_from(&path);
        }
        if let Some(legacy) = Self::legacy_path()
            && legacy != path
            && legacy.exists()
        {
            return Self::load_from(&legacy);
        }
        Self::default()
    }

    /// Persists settings to the default location; failures are non-fatal.
    pub fn save(&self) {
        if let Some(path) = Self::default_path() {
            let _ = self.save_to(&path);
        }
    }

    /// Directory for unsaved-document recovery snapshots. It sits beside the
    /// settings (or under `%LOCALAPPDATA%\rustypad\recovery`), never inside the
    /// versioned add-on folder.
    pub fn recovery_dir() -> Option<PathBuf> {
        let override_dir = Self::config_override();
        #[cfg(windows)]
        {
            let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
            let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
            recovery_dir_in(
                override_dir.as_deref(),
                local.as_deref(),
                appdata.as_deref(),
            )
        }
        #[cfg(not(windows))]
        {
            let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
            let home = std::env::var_os("HOME").map(PathBuf::from);
            recovery_dir_in(override_dir.as_deref(), data.as_deref(), home.as_deref())
        }
    }
}

/// Pure Windows path rule for settings.
#[cfg(windows)]
pub fn settings_path_in(override_dir: Option<&Path>, appdata: Option<&Path>) -> Option<PathBuf> {
    if let Some(dir) = override_dir.filter(|dir| !dir.as_os_str().is_empty()) {
        return Some(dir.join("settings.json"));
    }
    let appdata = appdata.filter(|dir| !dir.as_os_str().is_empty())?;
    Some(appdata.join("rustypad").join("settings.json"))
}

/// Pure non-Windows path rule for settings.
#[cfg(not(windows))]
pub fn settings_path_in(
    override_dir: Option<&Path>,
    xdg_config_home: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(dir) = override_dir.filter(|dir| !dir.as_os_str().is_empty()) {
        return Some(dir.join("settings.json"));
    }
    let base = if let Some(dir) = xdg_config_home.filter(|dir| !dir.as_os_str().is_empty()) {
        dir.to_path_buf()
    } else {
        home.filter(|dir| !dir.as_os_str().is_empty())?
            .join(".config")
    };
    Some(base.join("rustypad").join("settings.json"))
}

/// Pure Windows recovery directory rule.
#[cfg(windows)]
pub fn recovery_dir_in(
    override_dir: Option<&Path>,
    local_appdata: Option<&Path>,
    appdata: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(dir) = override_dir.filter(|dir| !dir.as_os_str().is_empty()) {
        return Some(dir.join("recovery"));
    }
    let base = local_appdata
        .filter(|dir| !dir.as_os_str().is_empty())
        .or_else(|| appdata.filter(|dir| !dir.as_os_str().is_empty()))?;
    Some(base.join("rustypad").join("recovery"))
}

/// Pure non-Windows recovery directory rule.
#[cfg(not(windows))]
pub fn recovery_dir_in(
    override_dir: Option<&Path>,
    xdg_data_home: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(dir) = override_dir.filter(|dir| !dir.as_os_str().is_empty()) {
        return Some(dir.join("recovery"));
    }
    let base = if let Some(dir) = xdg_data_home.filter(|dir| !dir.as_os_str().is_empty()) {
        dir.to_path_buf()
    } else {
        home.filter(|dir| !dir.as_os_str().is_empty())?
            .join(".local")
            .join("share")
    };
    Some(base.join("rustypad").join("recovery"))
}

/// Reads `CONFIG_DIR_ENV` from a supplied environment value (used by tests and
/// callers holding an alternative environment).
pub fn override_from_env_value(value: Option<&OsStr>) -> Option<PathBuf> {
    value.filter(|value| !value.is_empty()).map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "rustypad-settings-test-{}-{label}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn defaults_follow_rustyfiles_and_wrap_lines() {
        let settings = Settings::default();
        assert_eq!(settings.appearance, AppearanceMode::FollowRustyFiles);
        assert_eq!(settings.theme, ThemeSetting::System);
        assert!(settings.word_wrap);
    }

    #[test]
    fn settings_round_trip_through_json() {
        let dir = temp_dir("roundtrip");
        let path = dir.join("settings.json");
        let settings = Settings {
            appearance: AppearanceMode::Local,
            theme: ThemeSetting::Black,
            word_wrap: false,
        };
        settings.save_to(&path).unwrap();
        assert_eq!(Settings::load_from(&path), settings);
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"appearance\": \"local\""));
        assert!(text.contains("\"theme\": \"black\""));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_legacy_theme_value_never_blocks_following_rustyfiles() {
        let settings = Settings::parse_json(br#"{"theme":"dark","word_wrap":false}"#);
        assert_eq!(settings.appearance, AppearanceMode::FollowRustyFiles);
        assert_eq!(settings.theme, ThemeSetting::Dark);
        assert!(!settings.word_wrap);
        let settings = Settings::parse_json(br#"{"theme":"light"}"#);
        assert_eq!(settings.appearance, AppearanceMode::FollowRustyFiles);
        assert_eq!(settings.theme, ThemeSetting::Light);
        assert!(settings.word_wrap);
    }

    #[test]
    fn unknown_fields_and_broken_files_fall_back_safely() {
        assert_eq!(Settings::parse_json(b"{ not json"), Settings::default());
        assert_eq!(Settings::parse_json(b""), Settings::default());
        assert_eq!(Settings::parse_json(b"[]"), Settings::default());
        let settings = Settings::parse_json(
            br#"{"appearance":"future-mode","theme":"neon","word_wrap":"yes","extra":1}"#,
        );
        assert_eq!(settings, Settings::default());
        let settings =
            Settings::parse_json(br#"{"appearance":"follow_rustyfiles","word_wrap":false}"#);
        assert_eq!(settings.appearance, AppearanceMode::FollowRustyFiles);
        assert!(!settings.word_wrap);
        let settings = Settings::parse_json(br#"{"appearance":"local","theme":"black"}"#);
        assert_eq!(settings.appearance, AppearanceMode::Local);
        assert_eq!(settings.theme, ThemeSetting::Black);
        assert!(settings.word_wrap);
    }

    #[test]
    fn missing_and_corrupt_paths_fall_back_to_defaults() {
        let dir = temp_dir("broken");
        let path = dir.join("settings.json");
        assert_eq!(Settings::load_from(&path), Settings::default());
        fs::write(&path, b"{ not json").unwrap();
        assert_eq!(Settings::load_from(&path), Settings::default());
        fs::write(&path, br#"{"word_wrap":false}"#).unwrap();
        let partial = Settings::load_from(&path);
        assert!(!partial.word_wrap);
        assert_eq!(partial.appearance, AppearanceMode::FollowRustyFiles);
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn settings_and_recovery_paths_stay_outside_addon_folders() {
        let override_dir = Path::new(r"C:\Tests\cfg");
        let appdata = Path::new(r"C:\Users\me\AppData\Roaming");
        let local = Path::new(r"C:\Users\me\AppData\Local");
        assert_eq!(
            settings_path_in(Some(override_dir), Some(appdata)),
            Some(PathBuf::from(r"C:\Tests\cfg\settings.json"))
        );
        assert_eq!(
            settings_path_in(None, Some(appdata)),
            Some(PathBuf::from(
                r"C:\Users\me\AppData\Roaming\rustypad\settings.json"
            ))
        );
        assert_eq!(settings_path_in(None, None), None);
        assert_eq!(
            recovery_dir_in(Some(override_dir), Some(local), Some(appdata)),
            Some(PathBuf::from(r"C:\Tests\cfg\recovery"))
        );
        assert_eq!(
            recovery_dir_in(None, Some(local), Some(appdata)),
            Some(PathBuf::from(
                r"C:\Users\me\AppData\Local\rustypad\recovery"
            ))
        );
        assert_eq!(
            recovery_dir_in(None, None, Some(appdata)),
            Some(PathBuf::from(
                r"C:\Users\me\AppData\Roaming\rustypad\recovery"
            ))
        );
        assert_eq!(
            override_from_env_value(Some(OsStr::new("  "))),
            Some(PathBuf::from("  "))
        );
        assert_eq!(override_from_env_value(Some(OsStr::new(""))), None);
    }
}
