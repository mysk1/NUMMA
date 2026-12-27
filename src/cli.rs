use clap::{Args, Parser, Subcommand};

//numma update
// -q quiet     quiet mode (accepts default choices automatically)
// -p pretend   pretend (shows proposed changes without applying)

//numma
// list           lists mod folders and info about what version theyre on
// select <path>  selects a mod folder for next commands(so you dont have to be in the directory?)
// search <thing> search for a certain mod(if a version isnt specified, list all)
// -v -vv         verbose

//numma set       specific to one mod folder(can all be set in config.toml)
// -d directory   set minecraft mods folder (searches for config.toml here too)
// -m mc-version  sets target minecraft version
// -r required    sets required mods(wont update any if this mod's version is missing)
// -t threshold   sets minimum percentage amount of mods available to be updated to update entire mod folder

//numma add     adds mods(for the future?)

#[derive(Debug, Parser)]
#[command(name = "numma")]
#[command(version = "1.0")]
#[command(about = "A Minecraft mod updater", long_about = None)]
#[command(arg_required_else_help = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Update your mods to newer MC version
    Update(UpdateArgs),
    /// List mod folders and current versions
    List(ListArgs),
    /// Select a default mod folder
    Select(SelectArgs),
    /// Sets a new mod folder
    Set(SetArgs),
    /// Add a new mod
    Add(AddArgs),
    /// Initialize mod folder
    Init(InitArgs),
    /// Upgrade all mods available
    Upgrade(UpgradeArgs),
    /// Search for mods
    Search(SearchArgs),
}

#[derive(Debug, Args)]
pub struct UpdateArgs {
    /// Quiet mode (accepts default choices without prompting)
    #[arg(short, long)]
    pub quiet: bool,

    /// Pretend mode (shows proposed changes without applying)
    #[arg(short, long)]
    pub pretend: bool,

    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,
}

#[derive(Debug, Args)]
pub struct ListArgs {
    /// Lists all mod instances and mods inside
    #[arg(short, long)]
    pub all: bool,
}

#[derive(Debug, Args)]
pub struct SelectArgs {
    /// Path or identifier of mod folderr
    #[arg(help = "The path to the mod folder")]
    pub path: Option<String>,
}

#[derive(Debug, Args)]
pub struct SetArgs {
    /// Sets specific target minecraft version(defaults to newest)
    #[arg(short, long)]
    pub version: Option<String>,

    /// Sets the threshold value
    #[arg(short, long)]
    pub threshold: Option<f64>,

    /// Sets a required mods for update(by name or ID)
    #[arg(short, long)]
    pub required: Option<Vec<String>>,
}

#[derive(Debug, Args)]
pub struct AddArgs {
    #[arg(help = "Name or ID of the mod to add.")]
    pub name: String,
}

#[derive(Debug, Args)]
pub struct InitArgs {
    /// Set the name of initialized mod folder.
    #[arg(short, long)]
    pub name: Option<String>,
}

#[derive(Debug, Args)]
pub struct UpgradeArgs {}

#[derive(Debug, Args)]
pub struct SearchArgs {
    #[arg(help = "Name or ID of the mod to search")]
    pub query: String,
    /// Set the minecraft version to search for.
    #[arg(short, long)]
    pub version: Option<String>,
    /// Set the sorting criteria. Options: "relevance" "downloads" "follows" "newest" "updated". Defaults to relevance.
    #[arg(short, long)]
    pub index: Option<String>,
    /// Set the limit of respnses. Defaults to 10.
    #[arg(short, long)]
    pub limit: Option<i32>,
}

pub fn cli_parse() -> Result<Cli, clap::Error> {
    Cli::try_parse()
}
