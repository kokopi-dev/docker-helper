mod constants;
mod db;
mod http;
mod state;
mod views;

use anyhow::Result;
use cliclack::{intro, outro_cancel};

#[tokio::main]
async fn main() -> Result<()> {
    ctrlc::set_handler(|| {
        std::process::exit(0);
    })
    .expect("failed to set Ctrl+C handler");

    intro("Docker Helper")?;

    let mut services = Vec::new();

    // TODO i think we want to split off logic here into views
    loop {
        // View 1: user enters service name + version
        let Some(query) = views::search::run()? else {
            outro_cancel("See you next time.")?;
            return Ok(());
        };

        // View 2: fetch tags, fuzzy rank, pick one
        let Some(selected) = views::results::run(&query).await? else {
            // No results or cancelled — let them search again
            continue;
        };

        services.push(selected);

        // View 3: show list so far, ask to add another
        if !views::add_another::run(&services)? {
            break;
        }
    }

    if services.is_empty() {
        outro_cancel("Nothing selected.")?;
        return Ok(());
    }

    // View 4: final summary (+ future compose generator hook)
    views::summary::run(&services)?;

    Ok(())
}
