use anyhow::{Context, Result};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const APP_CACHE_DIR: &str = ".cache";
const TTL_HOURS: i64 = 24;

#[derive(Serialize, Deserialize)]
struct CacheEntry {
    fetched_at: DateTime<Utc>,
    tags: Vec<String>,
}

fn cache_path(slug: &str) -> Result<PathBuf> {
    let filename = format!("{}.json", slug.replace('/', "_"));

    // Place cache in .cache/ relative to wherever the binary is run from
    let dir = std::env::current_dir()
        .context("could not resolve current directory")?
        .join(APP_CACHE_DIR);

    std::fs::create_dir_all(&dir)
        .with_context(|| format!("could not create cache dir: {}", dir.display()))?;

    Ok(dir.join(filename))
}

/// Returns cached tags for `slug` if the entry exists and is younger than 24 h.
pub fn load(slug: &str) -> Option<Vec<String>> {
    let path = cache_path(slug).ok()?;
    let bytes = std::fs::read(&path).ok()?;
    let entry: CacheEntry = serde_json::from_slice(&bytes).ok()?;

    let age = Utc::now() - entry.fetched_at;
    if age > Duration::hours(TTL_HOURS) {
        return None; // stale -- caller should re-fetch
    }

    Some(entry.tags)
}

/// Writes `tags` for `slug` to disk, overwriting any previous entry.
pub fn store(slug: &str, tags: &[String]) -> Result<()> {
    let path = cache_path(slug)?;

    let entry = CacheEntry {
        fetched_at: Utc::now(),
        tags: tags.to_vec(),
    };

    let bytes = serde_json::to_vec_pretty(&entry).context("failed to serialise cache entry")?;
    std::fs::write(&path, bytes)
        .with_context(|| format!("failed to write cache file: {}", path.display()))?;

    Ok(())
}
