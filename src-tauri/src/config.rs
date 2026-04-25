use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    System,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::System
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TargetDisplayMode {
    Absolute,
    Relative,
}

impl Default for TargetDisplayMode {
    fn default() -> Self {
        TargetDisplayMode::Absolute
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    pub last_directory: Option<String>,
    #[serde(default)]
    pub theme: Theme,
    #[serde(default)]
    pub target_display_mode: TargetDisplayMode,
}

fn config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("symlink-gui").join("config.toml"))
}

pub fn load_config() -> Config {
    let Some(path) = config_path() else {
        return Config::default();
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Config::default();
    };
    toml::from_str(&text).unwrap_or_default()
}

pub fn save_config(config: &Config) -> std::io::Result<()> {
    let Some(path) = config_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = toml::to_string(config).unwrap_or_default();
    let tmp = path.with_extension("toml.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(tmp, path)?;
    Ok(())
}

pub fn clear_config() -> std::io::Result<()> {
    let Some(path) = config_path() else {
        return Ok(());
    };
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_defaults_target_display_mode() {
        let cfg = Config::default();
        assert_eq!(cfg.target_display_mode, TargetDisplayMode::Absolute);
    }

    #[test]
    fn config_target_display_mode_missing_defaults_to_absolute() {
        let toml = r#"last_directory = "/tmp"
theme = "dark"
"#;
        let cfg: Config = toml::from_str(toml).unwrap();
        assert_eq!(cfg.target_display_mode, TargetDisplayMode::Absolute);
    }

    #[test]
    fn config_target_display_mode_round_trips() {
        let cfg = Config {
            last_directory: None,
            theme: Theme::System,
            target_display_mode: TargetDisplayMode::Relative,
        };
        let toml_str = toml::to_string(&cfg).unwrap();
        let cfg2: Config = toml::from_str(&toml_str).unwrap();
        assert_eq!(cfg2.target_display_mode, TargetDisplayMode::Relative);
    }
}
