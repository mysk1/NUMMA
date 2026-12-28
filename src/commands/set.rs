// set command
use crate::cli::SetArgs;
use crate::config::{self, Config, create_config};
use anyhow::Result;

pub fn execute(args: SetArgs) -> Result<()> {
    if !crate::state::AppState::check_exists()? {
        println!(
            "\x1b[36mYou haven't initialized any packs yet.\nRun \x1b[1mnumma init\x1b[22m in your mods folder to initialize."
        );
        std::process::exit(0);
    }

    let config_parsed = config::load()?;

    let SetArgs {
        version, threshold, ..
    } = args;

    println!("ur version is {version:?}");

    let config_updated = Config {
        version: if let Some(ver) = version {
            ver
        } else {
            config_parsed.version
        },
        threshold: if let Some(t) = threshold {
            Some(t)
        } else {
            config_parsed.threshold
        },
        ..config_parsed
    };

    create_config(Some(config_updated))?;

    Ok(())
}
