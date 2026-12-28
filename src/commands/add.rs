use crate::cli::AddArgs;
use crate::config;
use crate::modrinth;
use crate::state;
use anyhow::Result;

pub fn execute(args: AddArgs) -> Result<()> {
    if !state::AppState::check_exists()? {
        println!(
            "\x1b[36mYou haven't initialized any packs yet.\nRun \x1b[1mnumma init\x1b[22m in your mods folder to initialize."
        );
        std::process::exit(0);
    }

    let AddArgs { name } = args;
    let client = modrinth::create_client()?;

    let active = state::AppState::active()?;
    let (pack_name, path) = active;

    let config = config::load()?;
    let added = modrinth::add_single(&name, &config.version, &config.modloader, &client, path);

    match added {
        Ok(c) => c,
        Err(_e) => {
            let query = vec![
                (String::from("query"), name),
                (String::from("version"), config.version),
                (String::from("categories"), config.modloader),
                (String::from("limit"), "10".to_string()),
            ];
            modrinth::search_modrinth(client, query)?;
            return Ok(());
        }
    }

    println!("\x1b[36;1mSuccessfully added {name} to {pack_name}!");

    Ok(())
}
