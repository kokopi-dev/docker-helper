use anyhow::{Context, Result};
use reqwest::{Client, StatusCode};
use serde::de::DeserializeOwned;
use std::time::Duration;

const TIMEOUT_SECS: u64 = 10;
const MAX_RETRIES: u32 = 3;
// Exponential backoff base in milliseconds
const BACKOFF_BASE_MS: u64 = 300;

/// A thin wrapper around `reqwest::Client` with timeout, retry, and
/// pagination built in. Construct once and reuse across all API calls.
///
/// # Example
/// ```no_run
/// let client = HttpClient::new()?;
/// let data: MyType = client.get("https://example.com/api").await?;
/// ```
pub struct HttpClient {
    inner: Client,
}

impl HttpClient {
    /// Builds a client with a fixed connect+read timeout.
    pub fn new() -> Result<Self> {
        let inner = Client::builder()
            .timeout(Duration::from_secs(TIMEOUT_SECS))
            .build()
            .context("failed to build HTTP client")?;

        Ok(Self { inner })
    }

    /// GETs a single URL and deserialises the JSON response body into `T`.
    /// Retries up to `MAX_RETRIES` times on transient failures (network
    /// errors and 5xx responses) with exponential backoff.
    pub async fn get<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let mut last_err = None;

        for attempt in 0..MAX_RETRIES {
            if attempt > 0 {
                let delay = BACKOFF_BASE_MS * (1 << (attempt - 1)); // 300, 600, 1200 ms
                tokio::time::sleep(Duration::from_millis(delay)).await;
            }

            match self.try_get(url).await {
                Ok(val) => return Ok(val),
                Err(e) => last_err = Some(e),
            }
        }

        Err(last_err.unwrap())
    }

    /// Follows paginated responses where each page carries a `next` URL,
    /// calling `extract` on each page to collect items into a flat `Vec<T>`.
    ///
    /// Stops when `next` is `None`, `max_items` is reached, or the page
    /// returns an empty result set.
    ///
    /// # Arguments
    /// - `url`        — the first page URL
    /// - `max_items`  — soft cap to avoid hammering APIs with huge tag lists
    /// - `extract`    — closure that pulls `(items, next_url)` out of each page
    pub async fn get_paginated<Page, Item, F>(
        &self,
        url: &str,
        max_items: usize,
        extract: F,
    ) -> Result<Vec<Item>>
    where
        Page: DeserializeOwned,
        F: Fn(Page) -> (Vec<Item>, Option<String>),
    {
        let mut all_items: Vec<Item> = Vec::new();
        let mut next_url = Some(url.to_string());

        while let Some(current_url) = next_url {
            if all_items.len() >= max_items {
                break;
            }

            let page: Page = self.get(&current_url).await?;
            let (items, next) = extract(page);

            if items.is_empty() {
                break;
            }

            all_items.extend(items);
            next_url = next;
        }

        Ok(all_items)
    }

    /// Single attempt — returns an error on network failure or non-2xx
    /// status that isn't worth retrying (4xx), propagates for retry on 5xx.
    async fn try_get<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let resp = self
            .inner
            .get(url)
            .header("Accept", "application/json")
            .send()
            .await
            .with_context(|| format!("network error fetching: {url}"))?;

        let status = resp.status();

        // 4xx errors are not retryable — bail immediately with a clear message
        if status.is_client_error() {
            return Err(anyhow::anyhow!(
                "HTTP {} for {}: {}",
                status,
                url,
                status.canonical_reason().unwrap_or("client error")
            ));
        }

        // 5xx — return error so the retry loop can back off and try again
        if status.is_server_error() {
            return Err(anyhow::anyhow!(
                "HTTP {} for {} (server error, will retry)",
                status,
                url
            ));
        }

        resp.json::<T>()
            .await
            .with_context(|| format!("failed to deserialise response from: {url}"))
    }
}
