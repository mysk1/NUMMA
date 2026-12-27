use crate::cli::AddArgs;
use crate::state::AppState;
use anyhow::Result;

pub fn execute(args: AddArgs) -> Result<()> {
    if !crate::state::AppState::check_exists()? {
        println!("\x1b[36mYou haven't initialized any packs yet.\nRun \x1b[1mnumma init\x1b[22m in your mods folder to initialize.");
        std::process::exit(0);
    }
    let AddArgs { name } = args;
    //must have a mod folder selected/be in one that has been init
    //can supply either the Slug or the ID. if nothing is found, do a search, and
    //return similar results.

    Ok(())
}
