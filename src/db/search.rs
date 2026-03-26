use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};

/// Searches `tags` for the best matches against `query`.
///
/// If `version` is `Some`, the tag list is first narrowed to entries
/// containing that version string (e.g. `"17"` keeps `"17"`, `"17.2"`,
/// `"17-alpine"`). The fuzzy matcher then ranks the narrowed set.
///
/// If `version` is `None`, the full tag list is ranked — tags containing
/// "alpine" are given a small priority boost since they're the preferred
/// default variant.
///
/// Returns tags sorted best-match first, capped at `limit`.
pub fn rank(tags: &[String], version: Option<&str>, limit: usize) -> Vec<String> {
    let matcher = SkimMatcherV2::default();

    // Build the query string for fuzzy matching
    let query = match version {
        Some(v) => v.to_string(),
        None => "alpine".to_string(), // prefer alpine when no version given
    };

    // Optionally pre-filter to tags that contain the version substring.
    // This keeps results relevant even when fuzzy scoring would surface
    // unrelated tags (e.g. "18" fuzzily matching "8" without pre-filter).
    let candidates: Vec<&String> = if let Some(v) = version {
        tags.iter().filter(|t| t.contains(v)).collect()
    } else {
        tags.iter().collect()
    };

    let mut scored: Vec<(i64, &String)> = candidates
        .into_iter()
        .filter_map(|tag| matcher.fuzzy_match(tag, &query).map(|score| (score, tag)))
        .collect();

    // Sort descending by score, then alphabetically for stable tie-breaking
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));

    scored
        .into_iter()
        .take(limit)
        .map(|(_, tag)| tag.clone())
        .collect()
}
