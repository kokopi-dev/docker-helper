use anyhow::Result;
use cliclack::input;

use crate::state::SearchQuery;

/// Renders two sequential prompts: service name and optional version.
///
/// Returns `None` if the user cancels (Ctrl+C / Escape is handled at the
/// `ctrlc` level in `main`, but cliclack errors also map to `None` here).
pub fn run() -> Result<Option<SearchQuery>> {
    let service: String = match input("Service name")
        .placeholder("e.g. postgres, redis, mongo")
        .interact()
    {
        Ok(v) => v,
        Err(_) => return Ok(None),
    };

    let service = service.trim().to_lowercase();
    if service.is_empty() {
        return Ok(None);
    }

    let version_raw: String = match input("Version")
        .placeholder("leave blank for latest alpine")
        .required(false)
        .interact()
    {
        Ok(v) => v,
        Err(_) => return Ok(None),
    };

    let version = {
        let v = version_raw.trim().to_string();
        if v.is_empty() {
            None
        } else {
            Some(v)
        }
    };

    Ok(Some(SearchQuery { service, version }))
}
