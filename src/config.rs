use anyhow::{bail, Context, Result};
use inquire::Confirm;
use serde::{Deserialize, Serialize};

use crate::state::AppState;
use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

#[derive(Deserialize, Serialize)]
pub struct Config {
    pub version: String,
    pub modloader: String,
    pub threshold: Option<f64>,
    pub mods: HashMap<String, ModInfo>,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct ModInfo {
    pub source: String, // placeholder for later
    pub id: String,
    pub required: Option<bool>,
}

const CONFIG: &str = "modlist.toml";

pub fn get_path() -> Result<PathBuf> {
    let state: AppState = AppState::load()?;
    let current = state.active;
    let mut path: PathBuf;

    if let Some(tup) = current {
        path = tup.1;
    } else {
        println!("No pack currently selected");
        std::process::exit(0);
    }

    path = path.join("{ CONFIG }");

    Ok(path)
}

pub fn read() -> Result<String> {
    let config = get_path()?;
    let to_string = fs::read_to_string(config)?;
    Ok(to_string)
}

pub fn parse(config_file: String) -> Result<Config, toml::de::Error> {
    toml::from_str(&config_file)
}

pub fn list(c: &Config) {
    let Config {
        modloader,
        mods,
        version,
        threshold,
    } = c;

    println!("Modloader: {modloader}");
    if let Some(t) = threshold {
        println!("Threshold: {t}");
    }
    println!("Your mods:");
    for name in mods.keys() {
        println!("name: {name}, version: {version}");
    }
}

pub fn create_config(maybe_config: Option<Config>) -> Result<()> {
    let default_config = Config {
        version: String::from("26.3"),
        modloader: String::from("fabric"),
        threshold: Some(0.9),
        mods: HashMap::from([(
            String::from("sodium"),
            ModInfo {
                source: String::from("modrinth"),
                id: String::from("AANobbMI"),
                required: Some(true),
            },
        )]),
    };

    let config = match maybe_config {
        Some(conf) => conf,
        None => default_config,
    };

    let toml_string = toml::to_string_pretty(&config)?;

    fs::write(get_path()?, toml_string)?;

    Ok(())
}

//loads the config to stop redundancy with the list and update subcommands
pub fn load() -> Result<Config> {
    let config = match read() {
        Ok(c) => c,
        Err(_p) => {
            if !prompt_create()? {
                bail!("No configuration found and none was created");
            } else {
                println!("\x1b[36mConfig created! Edit it, or run \x1b[1mnumma set");
                std::process::exit(0);
            }
        }
    };
    parse(config).with_context(|| format!("failed to parse {CONFIG}"))
}

//also i dont think we really have to follow the like no printing allowed outside of main idk its dumb and doesnt apply to us
pub fn prompt_create() -> Result<bool> {
    let create = Confirm::new("No manifest found in cwd, would you like to create one?")
        .with_default(true)
        .prompt()?;
    if create {
        println!("Creating default configuration...");
        create_config(None)?;
    }
    Ok(create)
}
