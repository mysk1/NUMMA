use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct AppState {
    pub active: Option<(String, PathBuf)>,
    pub all: Vec<(String, PathBuf)>,
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
}

impl AppState {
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
    pub fn add_entry(entry: Entry) -> Result<()> {
        let mut current = AppState::load()?;
        let entry_tuple = (entry.name, entry.path);

        let mut check = false;
        for (name, _) in &current.all {
            if name == (&entry_tuple.0) {
                check = true;
            }
        }

        current.active = Some(entry_tuple.clone());

        if !check {
            current.all.push(entry_tuple);
        }

        Self::write_file(current)?;
        Ok(())
    }
    pub fn write_file(state: AppState) -> Result<()> {
        let toml_string = toml::to_string_pretty(&state)?;
        let path = Self::get_state_path()?;

        fs::write(path, toml_string)?;

        Ok(())
    }
    pub fn active() -> Result<(String, PathBuf)> {
        let state = Self::load()?;
        let active = match state.active {
            Some(n) => n,
            None => {
                println!("No active pack folder. Run numma select");
                std::process::exit(0)
            }
        };
        Ok(active)
    }
    pub fn check_exists() -> Result<bool> {
        let appstate_path = Self::get_state_path()?;
        Ok(appstate_path.exists())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fake_toml() {
        let fake_toml = r#"
            active=["guy1" "path/to/guy"]
            all=[[ "guy1", "path/to/guy" ], [ "guy2", "path/to/otherguy" ]]
        "#;
    }
}
