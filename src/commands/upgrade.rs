use crate::cli::UpgradeArgs;

#[warn(unused_imports)]
use crate::modrinth;

use anyhow::Result;

pub fn execute(_meow: UpgradeArgs) -> Result<()> {
    if !crate::state::AppState::check_exists()? {
        println!("\x1b[36mYou haven't initialized any packs yet.\nRun \x1b[1mnumma init\x1b[22m in your mods folder to initialize.");
        std::process::exit(0);
    }
    Ok(())
}
