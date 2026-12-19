use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct AppState {
    pub active_mod_dir: Option<PathBuf>,
}

pub struct Entry {
    pub name: String,
    pub path: PathBuf,
}

impl AppState {
    //gets the path of the state file so like ~/.config/numma/state.toml
    fn get_state_path() -> Result<PathBuf> {
        let proj_dirs = ProjectDirs::from("com", "myscho", "numma")
            .ok_or_else(|| anyhow::anyhow!("Could not find home directory"))?;
        let dir = proj_dirs.data_dir();
        std::fs::create_dir_all(dir)?;
        Ok(dir.join("state.toml"))
    }
    pub fn load() -> Result<Self> {
        let path = Self::get_state_path()?;
        if !path.exists() {
            return Ok(AppState::default());
        }
        let content = fs::read_to_string(path)?;
        let state: AppState = toml::from_str(&content)?;
        Ok(state)
    }
}

pub fn add_entry(entry: Entry) -> Result<()> {
     
    Ok(())
}
