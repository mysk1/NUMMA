use anyhow::Result;
use inquire::Confirm;
use reqwest::blocking::Client;
use serde_json::Value;

use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

use crate::config::ModInfo;

#[derive(Default)]
pub struct Mod {
    pub source: String,
    pub id: String,
    pub name: String,
    pub api_body: String,
    pub filename: String,
    pub url: String,
    pub required: bool,
    pub available: bool,
}

pub fn create_client() -> Result<Client> {
    let client = Client::builder()
        .timeout(Duration::from_secs(30))
        .connect_timeout(Duration::from_secs(10))
        .user_agent("NUMMA")
        .build()?;
    Ok(client)
}

// TODO: make asynchronous with tokio
pub fn call_modrinth(
    mods: HashMap<String, ModInfo>,
    version: &str,
    loader: &str,
    client: &Client,
) -> Result<Vec<Mod>> {
    let mut responses: Vec<Mod> = Vec::new();

    for (name, info) in mods {
        let ModInfo {
            id,
            source,
            required,
        } = info;

        let mod_link = format!("https://api.modrinth.com/v2/project/{id}/version");

        let mut res = client
            .get(mod_link)
            .query(&[
                ("include_changelog", "false"),
                ("loaders", &format!("[\"{loader}\"]")),
                ("game_versions", &format!("[\"{version}\"]")),
            ]) // only include the stuff we want, keep it snappy
            .send()?;

        let mut body = String::new();
        res.read_to_string(&mut body)?;

        let required_matched;
        if let Some(req) = required {
            required_matched = req;
        } else {
            required_matched = false;
        };

        let mod_summary = Mod {
            required: required_matched,
            source,
            id: id.clone(),
            name: name.clone(),
            api_body: body,
            ..Default::default()
        };

        responses.push(mod_summary);
    }

    Ok(responses)
}

pub fn parse_modrinth(responses: Vec<Mod>) -> Result<Vec<Mod>> {
    let mut vec_mods: Vec<Mod> = Vec::new();

    for entry in responses {
        let parsed: Value = serde_json::from_str(&entry.api_body)?;

        let url = parsed[0]["files"][0]["url"].to_string();
        let filename = parsed[0]["files"][0]["filename"].to_string();

        let available = url != "null";

        let mod_summary = Mod {
            url,
            filename,
            available,
            ..entry
        };

        vec_mods.push(mod_summary);
    }

    Ok(vec_mods)
}

pub fn add_single(
    name: &str,
    version: &str,
    loader: &str,
    client: &Client,
    path: PathBuf,
) -> Result<()> {
    let mod_link = format!("https://api.modrinth.com/v2/project/{name}/version");

    let res = client
        .get(mod_link)
        .query(&[
            ("include_changelog", "false"),
            ("loaders", &format!("[\"{loader}\"]")),
            ("game_versions", &format!("[\"{version}\"]")),
        ])
        .send()?
        .error_for_status();

    let new_res: Value = match res {
        Ok(c) => c.json()?,
        Err(e) => {
            println!("Couldn't get a response. Searching instead...");
            return Err(e.into());
        }
    };

    let url = new_res[0]["files"][0]["url"].to_string();
    let filename = new_res[0]["files"][0]["filename"].to_string();

    let url_parsed = remove_quotes(&url);
    let filename_parsed = remove_quotes(&filename);

    let resp = reqwest::blocking::get(url_parsed)?;
    let body = resp.text()?;
    let mut out = std::fs::File::create(path.join(filename_parsed))?;
    std::io::copy(&mut body.as_bytes(), &mut out)?;

    Ok(())
}

pub fn search_modrinth(client: Client, query: Vec<(String, String)>) -> Result<()> {
    let parsed: Value = client
        .get("https://api.modrinth.com/v2/search")
        .query(&query)
        .send()?
        .error_for_status()?
        .json()?;

    let hits = parsed["hits"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Response isnt a json array!"))?;

    if hits.is_empty() {
        println!("No results found!");
        return Ok(());
    }

    let mut counter = 0;

    for hit in hits {
        counter += 1;
        let title = hit["title"].as_str().unwrap_or("(untitled)");
        let slug = hit["slug"].as_str().unwrap_or("");
        let downloads = hit["downloads"].as_u64().unwrap_or(0);
        println!(
            "\x1b[36;1m{counter}. {title} \x1b[37;22m({slug}) -- \x1b[37m{downloads} downloads"
        );
    }

    Ok(())
}

pub fn generate_summary(vec_mods: Vec<Mod>) -> Result<(Vec<(String, String)>, f64)> {
    let count_total = vec_mods.len();
    let mut count_found = 0u16;
    let mut downloadable_mods = Vec::new();

    for Mod {
        name,
        url,
        filename,
        available,
        required,
        ..
    } in vec_mods
    {
        if !available && required {
            anyhow::bail!(
                "The mod {name} was marked as required but wasn't found, cancelling operation."
            )
        };

        if available {
            println!("{name}: \x1b[32mFOUND ✔\x1b[0m");
            downloadable_mods.push((url, filename));
            count_found += 1;
        } else {
            println!("{name}: \x1b[31mNOT FOUND ✗\x1b[0m");
        };
    }

    println!("Found {count_found} out of {count_total} mods available to download");

    let ratio = count_found as f64 / count_total as f64;

    Ok((downloadable_mods, ratio))
}

pub fn download_files(links: Vec<(String, String)>) -> Result<()> {
    for link in links {
        let (url, filename) = link;

        let url_parsed = remove_quotes(&url);
        let filename_parsed = remove_quotes(&filename);

        let resp = reqwest::blocking::get(url_parsed)?;
        let body = resp.text()?;

        let active = crate::state::AppState::active()?;
        let (_pack_name, path) = active;

        let mut out = std::fs::File::create(path.join(filename_parsed))?;
        std::io::copy(&mut body.as_bytes(), &mut out)?;
    }

    Ok(())
}

fn remove_quotes(value: &str) -> &str {
    value.trim_matches(|c| c == '"' || c == '\'')
}

pub fn prompt_download() -> Result<bool> {
    let download = Confirm::new("Would you like to download the files?")
        .with_default(true)
        .prompt()?;
    Ok(download)
}
