/// Input produced by the `search` view — two prompts combined.
#[derive(Debug, Clone)]
pub struct SearchQuery {
    /// Raw service name typed by the user, e.g. "postgres".
    pub service: String,
    /// Optional version string, e.g. "17". `None` means the user left it blank → prefer latest/alpine.
    pub version: Option<String>,
}

/// A single confirmed service selection, output of the `results` view.
#[derive(Debug, Clone)]
pub struct SelectedService {
    /// Human-readable label shown in summaries, e.g. "postgres:17-alpine".
    pub image_ref: String,
}
