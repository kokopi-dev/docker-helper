use anyhow::Result;
use serde::Deserialize;

use crate::http::client::HttpClient;

const PAGE_SIZE: u32 = 100;
const MAX_TAGS: usize = 200;

#[derive(Deserialize)]
struct TagsPage {
    results: Vec<HubTag>,
    next: Option<String>,
}

#[derive(Deserialize)]
struct HubTag {
    name: String,
}

// TODO probably want an entire service to facilitate storage + version query
/// Stable-only tag filter. Keeps bare semver and alpine/slim variants.
fn is_stable(tag: &str) -> bool {
    let t = tag.to_lowercase();

    // Must start with a digit — filters out named tags like "latest", "edge"
    if !t
        .chars()
        .next()
        .map(|c| c.is_ascii_digit())
        .unwrap_or(false)
    {
        return false;
    }

    let blocklist = [
        "rc", "beta", "alpha", "nightly", "edge", "preview", "dev", "windows", "server",
    ];
    !blocklist.iter().any(|b| t.contains(b))
}

/// Fetches stable tags for a Docker Hub image slug.
pub async fn fetch_tags(slug: &str) -> Result<Vec<String>> {
    let base_url = if slug.contains('/') {
        format!("https://hub.docker.com/v2/repositories/{}/tags", slug)
    } else {
        format!(
            "https://hub.docker.com/v2/repositories/library/{}/tags",
            slug
        )
    };

    let first_page = format!("{base_url}?page_size={PAGE_SIZE}&ordering=last_updated");

    let client = HttpClient::new()?;

    let tags = client
        .get_paginated::<TagsPage, String, _>(&first_page, MAX_TAGS, |page| {
            let items = page
                .results
                .into_iter()
                .filter(|t| is_stable(&t.name))
                .map(|t| t.name)
                .collect();
            (items, page.next)
        })
        .await?;

    Ok(tags)
}
