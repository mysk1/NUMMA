use anyhow::Result;

pub mod cli;
pub mod config;
pub mod files;
pub mod modrinth;
pub mod state;

pub mod commands;

use cli::Commands;

pub fn run() -> Result<()> {
    let args = cli::cli_parse().unwrap_or_else(|error| error.exit());

    match args.command {
        Commands::Update(update_args) => commands::update::execute(update_args)?,
        Commands::List(list_args) => commands::list::execute(list_args)?,
        Commands::Select(select_args) => commands::select::execute(select_args)?,
        Commands::Set(set_args) => commands::set::execute(set_args)?,
        Commands::Add(add_args) => commands::add::execute(add_args)?,
        Commands::Init(init_args) => commands::init::execute(init_args)?,
        Commands::Upgrade(upgrade_args) => commands::upgrade::execute(upgrade_args)?,
        Commands::Search(search_args) => commands::search::execute(search_args)?,
    }
    Ok(())
}
