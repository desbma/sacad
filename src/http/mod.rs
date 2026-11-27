//! Common HTTP code

use std::{
    collections::{HashMap, VecDeque, hash_map},
    fmt,
    io::Write,
    num::NonZeroUsize,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
    time::Duration,
};

use anyhow::Context as _;
use cache::Cache;
use const_format::formatcp;
use futures_util::StreamExt as _;
use parking_lot::{Mutex, RwLock};
use reqwest::{IntoUrl, StatusCode, Url};
use tokio::time::Instant;

use crate::{
    cl::SourceName,
    cover,
    source::{self, RateLimit, Source},
};

mod cache;

/// Default user agent unless overriden by source
pub(crate) const USER_AGENT: &str = formatcp!(
    "{}/{} (https://github.com/desbma/sacad)",
    env!("CARGO_PKG_NAME"),
    env!("CARGO_PKG_VERSION")
);

/// Cache for a source API responses
type ApiCache = Cache<cache::Lz4Compressor>;
/// Cache for thumbnails
type ThumbnailCache = Cache<cache::NullCompressor>;

/// Per source HTTP interface
pub(crate) struct SourceHttpClient {
    /// Client
    client: reqwest::Client,
    /// Local source API response cache
    api_cache: Arc<ApiCache>,
    /// Local thumbnail cache
    thumbnail_cache: Arc<ThumbnailCache>,
    /// Rate limit state
    rate_limit: Arc<RateLimitWindow>,
}

/// Per source HTTP clients shared across searches
/// This is needed because we can have at most one cache of each kind per source per process
static SOURCE_CLIENTS: LazyLock<RwLock<HashMap<SourceName, Arc<SourceHttpClient>>>> =
    LazyLock::new(RwLock::default);

/// Compute the default cache directory from XDG base directories
pub(crate) fn default_cache_dir() -> anyhow::Result<PathBuf> {
    let dirs = directories::ProjectDirs::from("", "", env!("CARGO_PKG_NAME"))
        .context("Unable to compute cache directory")?;
    Ok(dirs.cache_dir().to_owned())
}

/// Get the HTTP status carried by a request error, if any
pub(crate) fn status(err: &anyhow::Error) -> Option<StatusCode> {
    err.downcast_ref::<reqwest::Error>()
        .and_then(reqwest::Error::status)
}

impl SourceHttpClient {
    /// Create a new HTTP client with a source's settings, a given rate limit, and given caches
    fn new(
        source: &dyn Source,
        rate_limit: Arc<RateLimitWindow>,
        api_cache: Arc<ApiCache>,
        thumbnail_cache: Arc<ThumbnailCache>,
    ) -> anyhow::Result<Self> {
        let client = reqwest::Client::builder()
            .user_agent(source.user_agent())
            .timeout(source.timeout())
            .default_headers(source.common_headers())
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self {
            client,
            api_cache,
            thumbnail_cache,
            rate_limit,
        })
    }

    /// Get or create the process-wide HTTP client for `source_name`.
    /// An existing client is returned without using `source` or `cache_dir`
    pub(crate) fn get(
        source_name: SourceName,
        source: &dyn Source,
        cache_dir: &Path,
    ) -> anyhow::Result<Arc<Self>> {
        if let Some(client) = SOURCE_CLIENTS.read().get(&source_name) {
            return Ok(Arc::clone(client));
        }

        let mut clients = SOURCE_CLIENTS.write();
        let client = match clients.entry(source_name) {
            // Another thread added the client after our check with the read lock
            hash_map::Entry::Occupied(entry) => entry.into_mut(),
            hash_map::Entry::Vacant(entry) => {
                let api_cache = Arc::new(
                    Cache::new(source_name, source::RESPONSE_MAX_AGE, cache_dir)
                        .with_context(|| format!("Failed to initialize {source_name} api cache"))?,
                );
                let thumbnail_cache = Arc::new(
                    ThumbnailCache::new(
                        format!("{source_name}_thumbs"),
                        cover::THUMBNAIL_MAX_AGE,
                        cache_dir,
                    )
                    .with_context(|| {
                        format!("Failed to initialize {source_name} thumbnail cache")
                    })?,
                );
                entry.insert(Arc::new(Self::new(
                    source,
                    Arc::new(RateLimitWindow::new(&source.rate_limit())?),
                    api_cache,
                    thumbnail_cache,
                )?))
            }
        };
        Ok(Arc::clone(client))
    }

    /// Create a new HTTP client sharing this client's caches and rate limit, with a source's settings
    #[cfg(test)]
    pub(crate) fn isolated(&self, source: &dyn Source) -> anyhow::Result<Self> {
        Self::new(
            source,
            Arc::clone(&self.rate_limit),
            Arc::clone(&self.api_cache),
            Arc::clone(&self.thumbnail_cache),
        )
    }

    /// Replace the rate limit with a new one
    #[cfg(test)]
    pub(crate) fn with_rate_limit(self, rate_limit: &RateLimit) -> anyhow::Result<Self> {
        Ok(Self {
            rate_limit: Arc::new(RateLimitWindow::new(rate_limit)?),
            ..self
        })
    }

    /// Wait if needed to respect rate limit
    async fn wait(&self) {
        while let Some(time_to_sleep) = self.rate_limit.wait_for() {
            log::debug!(
                "Waiting for {:.3}s because of rate limit",
                time_to_sleep.as_secs_f64()
            );
            tokio::time::sleep(time_to_sleep).await;
        }
    }

    /// Probe URL with a HEAD request, return true if it succeeds
    /// Note: not subject to rate limit because it is used for static resources
    pub(crate) async fn head(&self, url: Url) -> anyhow::Result<bool> {
        log::trace!("HEAD {url}");
        Ok(self
            .client
            .head(url.clone())
            .send()
            .await
            .with_context(|| format!("Internal HTTP error for URL {url:?}"))?
            .status()
            .is_success())
    }

    /// Download a cover, avoiding cache
    /// Note: not subject to rate limit because it is used for static resources
    pub(crate) async fn download_cover<U, W>(&self, url: U, mut writer: W) -> anyhow::Result<()>
    where
        U: IntoUrl,
        W: Write,
    {
        log::debug!("Downloading {}...", url.as_str());
        let response = self
            .client
            .get(url)
            .timeout(Duration::from_mins(1))
            .send()
            .await?;

        anyhow::ensure!(
            response.status().is_success(),
            "Request failed with status: {}",
            response.status()
        );

        let mut stream = response.bytes_stream();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.context("Failed to download chunk")?;
            writer
                .write_all(&chunk)
                .context("Failed to write chunk to file")?;
        }

        Ok(())
    }

    /// Download a thumbnail, or get it from cache
    pub(crate) async fn download_thumbnail<U>(&self, url: U) -> anyhow::Result<Vec<u8>>
    where
        U: AsRef<str> + IntoUrl + Clone,
    {
        Ok(self
            .thumbnail_cache
            .get_or_set(url.clone(), async {
                let mut writer = Vec::new();
                self.download_cover(url, &mut writer).await?;
                Ok(writer)
            })
            .await?)
    }

    /// Send a GET request to URL or get it from cache
    async fn get_api(&self, url: Url) -> anyhow::Result<Vec<u8>> {
        log::trace!("GET {url}");
        let cache_key = url.as_str().to_owned();
        if let Some(cache_hit) = self
            .api_cache
            .get(&cache_key)
            .with_context(|| format!("Cache retrieval failed for key {cache_key:?}"))?
        {
            log::trace!("Cache hit for key {cache_key:?}");
            Ok(cache_hit)
        } else {
            self.wait().await;
            let response = self
                .client
                .get(url)
                .send()
                .await
                .with_context(|| format!("Internal HTTP error for URL {cache_key:?}"))?
                .error_for_status()
                .with_context(|| format!("HTTP error for URL {cache_key:?}"))?;
            let data = response.bytes().await?;
            self.api_cache.set(&cache_key, &data)?;
            Ok(data.into())
        }
    }

    /// Send a GET request to URL or get it from cache, parse response as JSON
    pub(crate) async fn get_json<R>(&self, url: Url) -> anyhow::Result<R>
    where
        R: serde::de::DeserializeOwned,
    {
        let data = self.get_api(url).await?;
        log::trace!("{}", String::from_utf8_lossy(&data));
        let r: R = serde_json::from_slice(&data)?;
        Ok(r)
    }

    /// Send a GET request to URL or get it from cache, parse response as XML
    pub(crate) async fn get_xml<R>(&self, url: Url) -> anyhow::Result<R>
    where
        R: fmt::Debug + serde::de::DeserializeOwned,
    {
        let data = self.get_api(url).await?;
        let data_s = str::from_utf8(&data).context("Failed to decode string")?;
        log::trace!("{data_s}");
        let r: R = quick_xml::de::from_str(data_s)?;
        Ok(r)
    }
}

/// Current rate limit state
struct RateLimitWindow {
    /// Send times of the last requests, at most `limit`
    sent: Mutex<VecDeque<Instant>>,
    /// Duration of any window in which `limit` applies
    length: Duration,
    /// Maximum request count in any window of duration `length`
    limit: NonZeroUsize,
}

impl RateLimitWindow {
    /// Create a new rate limit state, enforcing a given rate limit
    fn new(rate_limit: &RateLimit) -> anyhow::Result<Self> {
        Ok(Self {
            sent: Mutex::new(VecDeque::with_capacity(rate_limit.max_count)),
            length: rate_limit.time,
            limit: NonZeroUsize::new(rate_limit.max_count)
                .context("Rate limit must allow at least one request")?,
        })
    }

    /// Update rate limit state, and return None if request can be sent, or duration to wait
    /// If a duration is returned, this must be called again before sending any request
    fn wait_for(&self) -> Option<Duration> {
        let mut sent = self.sent.lock();
        let now = Instant::now();
        if sent.len() == self.limit.get()
            && let Some(&oldest) = sent.front()
        {
            let time_to_wait = self
                .length
                .saturating_sub(now.saturating_duration_since(oldest));
            if !time_to_wait.is_zero() {
                return Some(time_to_wait);
            }
            sent.pop_front();
        }
        sent.push_back(now);
        None
    }
}

#[cfg(test)]
mod tests {
    use std::{io::Read as _, net::TcpListener, thread};

    use tokio::time;

    use super::*;
    use crate::source::tests::TEST_CACHE_DIR;

    #[test]
    fn get_shares_client() {
        let source: Box<dyn Source> = (&SourceName::CoverArtArchive).into();
        let http1 =
            SourceHttpClient::get(SourceName::CoverArtArchive, &*source, TEST_CACHE_DIR.path())
                .unwrap();
        let http2 =
            SourceHttpClient::get(SourceName::CoverArtArchive, &*source, TEST_CACHE_DIR.path())
                .unwrap();
        assert!(Arc::ptr_eq(&http1, &http2));
    }

    #[test]
    fn isolated_shares_rate_limit() {
        let source: Box<dyn Source> = (&SourceName::CoverArtArchive).into();
        let http =
            SourceHttpClient::get(SourceName::CoverArtArchive, &*source, TEST_CACHE_DIR.path())
                .unwrap();
        let isolated = http.isolated(&*source).unwrap();
        assert!(Arc::ptr_eq(&http.rate_limit, &isolated.rate_limit));
    }

    #[tokio::test(start_paused = true)]
    async fn rate_limit_sliding_window() {
        let state =
            RateLimitWindow::new(&RateLimit::requests_per(2, Duration::from_secs(10))).unwrap();
        assert_eq!(state.wait_for(), None);
        time::advance(Duration::from_secs(9)).await;
        assert_eq!(state.wait_for(), None);
        time::advance(Duration::from_secs(2)).await;
        assert_eq!(state.wait_for(), None);
        time::advance(Duration::from_secs(1)).await;
        assert_eq!(state.wait_for(), Some(Duration::from_secs(7)));
        assert_eq!(state.wait_for(), Some(Duration::from_secs(7)));
        time::advance(Duration::from_secs(7)).await;
        assert_eq!(state.wait_for(), None);
        assert_eq!(state.wait_for(), Some(Duration::from_secs(2)));
    }

    #[tokio::test]
    async fn download_cover_ignores_rate_limit() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = Url::parse(&format!(
            "http://{addr}/cover.jpg",
            addr = listener.local_addr().unwrap()
        ))
        .unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 1024];
            let _ = stream.read(&mut request).unwrap();
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .unwrap();
        });
        let source: Box<dyn Source> = (&SourceName::CoverArtArchive).into();
        let http =
            SourceHttpClient::get(SourceName::CoverArtArchive, &*source, TEST_CACHE_DIR.path())
                .unwrap()
                .isolated(&*source)
                .unwrap()
                .with_rate_limit(&RateLimit::requests_per(1, Duration::from_hours(1)))
                .unwrap();

        http.download_cover(url, Vec::new()).await.unwrap();
        server.join().unwrap();

        assert_eq!(http.rate_limit.wait_for(), None);
    }
}
