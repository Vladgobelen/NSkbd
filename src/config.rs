use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::Write,
    path::PathBuf,
};

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct AppConfig {
    pub window_layout_map: HashMap<String, u8>,
    pub hotkeys: HashMap<String, String>,
    #[serde(default)]
    pub enable_spell_check: bool,
    #[serde(default)]
    pub python_interpreter: Option<String>,
}

impl AppConfig {
    pub fn load_from_file(path: &PathBuf) -> Result<Self> {
        let mut config = if path.exists() {
            serde_json::from_str(&fs::read_to_string(path)?)?
        } else {
            AppConfig {
                window_layout_map: HashMap::new(),
                hotkeys: HashMap::new(),
                enable_spell_check: false,
                python_interpreter: None,
            }
        };

        let mut changed = false;
        if !config.hotkeys.contains_key("add_window") {
            config
                .hotkeys
                .insert("add_window".into(), "ctrl shift q".into());
            changed = true;
        }
        if !config.hotkeys.contains_key("toggle_spell") {
            config
                .hotkeys
                .insert("toggle_spell".into(), "ctrl shift l".into());
            changed = true;
        }
        let python_ok = matches!(&config.python_interpreter, Some(s) if !s.is_empty());
        if !python_ok {
            config.python_interpreter = Some(crate::constants::default_python_interpreter());
            changed = true;
        }
        if changed {
            config.save_to_file(path)?;
        }
        Ok(config)
    }

    pub fn save_to_file(&self, path: &PathBuf) -> Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        let mut file = File::create(path)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        Ok(())
    }
}