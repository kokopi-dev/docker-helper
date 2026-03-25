mod constants;

use anyhow::Result;
use cliclack::{intro, multiselect, outro, outro_cancel};
use constants::ServiceOption;
use constants::storages::STORAGE_OPTIONS;

fn prompt(message: &str, options: &[ServiceOption]) -> Result<Option<Vec<&'static str>>> {
    let mut prompt = multiselect(message);

    for opt in options {
        prompt = prompt.item(opt.id, opt.label, opt.hint);
    }

    match prompt.interact() {
        Ok(selected) => Ok(Some(selected)),
        Err(_) => Ok(None),
    }
}

fn main() -> Result<()> {
    ctrlc::set_handler(|| {
        std::process::exit(0);
    })
    .expect("failed to set Ctrl+C handler");

    intro("Docker Helper")?;

    // Storage selection
    let Some(storage) = prompt(
        "Select your storage services. (space to select)",
        STORAGE_OPTIONS,
    )?
    else {
        outro_cancel("See you next time.")?;
        return Ok(());
    };

    // TODO later implementation
    // Language + toolchain selection
    // let Some(languages) = prompt(
    //     "Select your language and toolchain. (space to select)",
    //     LANGUAGE_OPTIONS,
    // )?
    // else {
    //     outro_cancel("See you next time.")?;
    //     return Ok(());
    // };

    // Summary
    match storage.is_empty() {
        true => outro("Nothing selected.")?,
        _ => {
            let mut parts = Vec::new();
            if !storage.is_empty() {
                parts.push(format!("storage: {}", storage.join(", ")));
            }
            outro(format!("You picked — {}", parts.join(" · ")))?;
        }
    }

    Ok(())
}
