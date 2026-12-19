use crate::cli::InitArgs;
use crate::config;
use anyhow::Result;

pub fn execute(args: InitArgs) -> Result<()> {
    let InitArgs { name } = args;

    config::create_config(None)?;
    Ok(())
}
