use anyhow::Result;

use crate::state::AppState;
use std::path::PathBuf;
use std::fs;

fn move_to_old() -> Result<()> {
    let state: AppState = AppState::load()?;
    let cur = state.active;
    let path: PathBuf;

    if let Some(tup) = cur {
       path = tup.1;
    } else {
        println!("No pack currently selected");
        return Ok(())
    }
    
    let exist: bool = fs::exists(path.join(".old"))?;
    if exist {
        fs::create_dir(path.join(".old"))?;
    }

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let path = entry.path();
        
        if let Some(ext) = path.extension() {
            if ext == "jar" {
                fs::rename(&path, &path.join(".old"))?;
            }
        }
    }


    Ok(())
}
