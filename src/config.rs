use std::{path::Path, time::Duration};

use regex::Regex;
use serde::{Deserialize, Deserializer};

#[derive(Debug, Deserialize)]
pub struct Config {
    pub pad_name: String,
    #[serde(default)]
    pub mouse_grab_hotkey: Option<String>,
    #[serde(default)]
    pub emulate_other_keyboard_keys: bool,
    #[serde(default)]
    pub mouse: Vec<MouseMapping>,
    #[serde(default)]
    pub button: Vec<ButtonMapping>,
}

impl Config {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config = toml::from_str(&content)?;
        Ok(config)
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct MouseMapping {
    #[serde(with = "serde_regex")]
    pub name: Regex,
    pub stick: Stick,
    #[serde(default = "default_sensitivity")]
    pub sensitivity: f64,
    #[serde(deserialize_with = "duration_from_f64")]
    pub release_timeout: Duration,
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Stick {
    Left,
    Right,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ButtonMapping {
    #[serde(with = "serde_regex")]
    pub name: Regex,
    pub input: String,
    pub output: String,
}

fn default_sensitivity() -> f64 {
    80_000.0
}

fn duration_from_f64<'de, D>(deserializer: D) -> Result<Duration, D::Error>
where
    D: Deserializer<'de>,
{
    let millis = u64::deserialize(deserializer)?;
    Ok(Duration::from_millis(millis))
}
