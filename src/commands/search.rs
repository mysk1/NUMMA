use crate::cli::SearchArgs;
use crate::modrinth;
use anyhow::Result;

impl SearchArgs {
    fn create_query(self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        query.push((String::from("query"), self.query));
        if let Some(v) = self.version {
            query.push((String::from("version"), v));
        };
        if let Some(i) = self.index {
            query.push((String::from("index"), i));
        };
        if let Some(l) = self.limit {
            query.push((String::from("limit"), l.to_string()));
        };
        query
    }
}

pub fn execute(args: SearchArgs) -> Result<()> {
    // maybe impl block on search args, add it to a vector
    // have to add "fabric" category

    let client = modrinth::create_client()?;
    let query = args.create_query();
    modrinth::search_modrinth(client, query)?;
    // then return as a prompt, 1 2 3 q etc?
    // then give more info on a mod based on what is chosen.
    Ok(())
}
