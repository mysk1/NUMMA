use crate::cli::SelectArgs;
use crate::state;
use crate::state::AppState;

use std::path::PathBuf;

use anyhow::Result;

fn show_all() -> Result<()> {
    if !crate::state::AppState::check_exists()? {
        println!(
            "\x1b[36mCan't select a pack if you haven't initialized any.\nRun \x1b[1mnumma init\x1b[22m in your mods folder to initialize."
        );
        std::process::exit(0);
    }

    let state = state::AppState::load()?;
    let active = match state.active {
        Some(tup) => format!("{} at {:?}", tup.0, tup.1),
        None => String::from("Nothing currently selected!"),
    };

    println!("\x1b[1;32mCurrently selected pack:\x1b[0m");
    println!("{active}\n");

    println!("\x1b[1;32mAll packs:\x1b[0m");
    for tup in state.all {
        println!("{} at {:?}", tup.0, tup.1);
    }

    Ok(())
}

fn select(name: String) -> Result<()> {
    let mut current = AppState::load()?;

    let mut check = false;
    let mut path = PathBuf::new();
    for (n, p) in &current.all {
        if &name == n {
            check = true;
            path = p.to_path_buf();
        }
    }

    if check {
        current.active = Some((name, path));
    } else {
        println!("No pack matching that name found");
    };

    AppState::write_file(current)?;

    Ok(())
}

pub fn execute(args: SelectArgs) -> anyhow::Result<()> {
    let path = args.path;

    match path {
        Some(p) => select(p)?,
        None => show_all()?,
    };

    Ok(())
}
