use crate::cli::InitArgs;
use crate::config;
use crate::state::AppState;
use crate::state::Entry;

use std::env::current_dir;

use anyhow::Result;

pub fn execute(args: InitArgs) -> Result<()> {
    let InitArgs { name } = args;

    config::create_config(None)?;
    let path = current_dir()?;
    let derived_name = path.file_name().ok_or_else(|| anyhow::anyhow!("poop"))?;
    let derived_name_str = derived_name.to_string_lossy().to_owned();

    let entry_name = if let Some(n) = name {
        n
    } else {
        String::from(derived_name_str)
    };

    let entry = Entry {
        name: entry_name,
        path: path,
    };

    println!("{entry:?}");

    AppState::add_entry(entry)?;

    Ok(())
}
