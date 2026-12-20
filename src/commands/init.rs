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
    // TODO: fix stupid expects
    let derived_name = path.file_name().expect("ermm report to github");
    let derived_name_str = derived_name.to_str().expect("ermm report to github");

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
