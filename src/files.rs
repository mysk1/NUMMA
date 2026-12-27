use anyhow::Result;

use crate::state::AppState;
use std::fs;
use std::path::PathBuf;

pub fn move_to_old() -> Result<()> {
    let state: AppState = AppState::load()?;
    let cur = state.active;

    let state_path: PathBuf;

    if let Some(tup) = cur {
        state_path = tup.1;
    } else {
        println!("No pack currently selected");
        return Ok(());
    }

    let moved_path: PathBuf = state_path.join(".old");

    let exist: bool = fs::exists(&moved_path)?;
    if !exist {
        fs::create_dir(&moved_path)?;
    }

    for entry in fs::read_dir(&state_path)? {
        let entry = entry?;
        let p = entry.path();
        let file_name = p
            .file_name()
            .ok_or_else(|| anyhow::anyhow!("pls report on github :)"))?;

        if let Some(ext) = p.extension() {
            if ext == "jar" {
                fs::rename(&p, &moved_path.join(file_name))?;
            }
        }
    }

    Ok(())
}
