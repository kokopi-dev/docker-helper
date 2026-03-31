use anyhow::Result;
use cliclack::{select, spinner};

use crate::{
    db::{cache, hub, search},
    state::{SearchQuery, SelectedService},
};

const MAX_RESULTS: usize = 10;

/// Resolves tags for the queried service (cache -> Docker Hub), runs fuzzy
/// ranking, and presents a single-select list to the user.
///
/// Returns `None` on cancellation or if no tags were found.
pub async fn run(query: &SearchQuery) -> Result<Option<SelectedService>> {
    let slug = &query.service;

    // --- 1. Resolve tags (cache-first) ---
    let tags = match cache::load(slug) {
        Some(cached) => cached,
        None => {
            let sp = spinner();
            sp.start(format!("Fetching tags for '{}'...", slug));

            match hub::fetch_tags(slug).await {
                Ok(tags) if tags.is_empty() => {
                    sp.stop(format!("No stable tags found for '{}'.", slug));
                    return Ok(None);
                }
                Ok(tags) => {
                    sp.stop(format!("Found {} tags for '{}'.", tags.len(), slug));
                    // Cache immediately after a successful fetch
                    if let Err(e) = cache::store(slug, &tags) {
                        eprintln!("warning: could not write cache: {e}");
                    }
                    tags
                }
                Err(e) => {
                    sp.stop(format!("Could not reach Docker Hub: {e}"));
                    return Ok(None);
                }
            }
        }
    };

    // --- 2. Fuzzy rank ---
    let ranked = search::rank(&tags, query.version.as_deref(), MAX_RESULTS);

    if ranked.is_empty() {
        cliclack::note(
            "No results",
            format!(
                "No tags matched '{}' for '{}'.\nTry a different version or leave version blank.",
                query.version.as_deref().unwrap_or(""),
                slug
            ),
        )?;
        return Ok(None);
    }

    // --- 3. Single-select ---
    let mut prompt = select(format!("Select a '{}' version", slug));

    for tag in &ranked {
        let image_ref = format!("{}:{}", slug, tag);
        prompt = prompt.item(image_ref.clone(), image_ref, "");
    }

    match prompt.interact() {
        Ok(image_ref) => Ok(Some(SelectedService { image_ref })),
        Err(_) => Ok(None),
    }
}
