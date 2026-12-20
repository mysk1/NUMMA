// set command
use crate::cli::SetArgs;
use crate::config::{self, Config, create_config};
use anyhow::Result;

pub fn execute(args: SetArgs) -> Result<()> {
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
