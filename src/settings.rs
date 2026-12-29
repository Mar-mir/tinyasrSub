use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tone {
    Auto,
    Informal,
    Formal,
    PluralYou,
}

impl Tone {
    pub fn ctrl_mask(self) -> u32 {
        match self {
            Tone::Auto => 0,
            Tone::Informal => 2,
            Tone::Formal => 4,
            Tone::PluralYou => 8,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Tone::Auto => "خودکار",
            Tone::Informal => "غیررسمی",
            Tone::Formal => "رسمی",
            Tone::PluralYou => "شما جمع",
        }
    }
    pub const ALL: [Tone; 4] = [Tone::Informal, Tone::Formal, Tone::Auto, Tone::PluralYou];
}

impl std::fmt::Display for Tone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub tone: Tone,
    pub source_language: String,
    /// Hex color like "#FFA500". Empty string means no color tag.
    pub subtitle_color: String,
    /// Empty means beside the input file.
    pub output_folder: String,
    pub ask_before_overwrite: bool,
    pub beam: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            tone: Tone::Informal,
            source_language: "en".to_string(),
            subtitle_color: "#FFA500".to_string(),
            output_folder: String::new(),
            ask_before_overwrite: true,
            beam: 4,
        }
    }
}

pub fn app_data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("TINYASRSUB_DATA") {
        return PathBuf::from(dir);
    }
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("tinyasrSub");
        }
    }
    #[cfg(not(windows))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            return PathBuf::from(xdg).join("tinyasrSub");
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".local/share/tinyasrSub");
        }
    }
    PathBuf::from(".tinyasrSub")
}

pub fn local_data_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local).join("tinyasrSub");
        }
    }
    app_data_dir()
}

pub fn models_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("TINYASRSUB_MODELS") {
        return PathBuf::from(dir);
    }
    local_data_dir().join("models")
}

impl Settings {
    pub fn path() -> PathBuf {
        app_data_dir().join("settings.json")
    }
    pub fn load() -> Settings {
        let path = Self::path();
        match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Settings::default(),
        }
    }
    pub fn save(&self) {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(&path, text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_run_defaults() {
        let s = Settings::default();
        assert_eq!(s.tone, Tone::Informal);
        assert_eq!(s.subtitle_color, "#FFA500");
        assert_eq!(s.source_language, "en");
        assert_eq!(s.beam, 4);
    }
    #[test]
    fn tone_ctrl_values() {
        assert_eq!(Tone::Auto.ctrl_mask(), 0);
        assert_eq!(Tone::Informal.ctrl_mask(), 2);
        assert_eq!(Tone::Formal.ctrl_mask(), 4);
        assert_eq!(Tone::PluralYou.ctrl_mask(), 8);
    }
    #[test]
    fn settings_survive_roundtrip() {
        let mut s = Settings::default();
        s.tone = Tone::Formal;
        s.source_language = "ja".to_string();
        let text = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&text).unwrap();
        assert_eq!(back.tone, Tone::Formal);
        assert_eq!(back.source_language, "ja");
    }
}
