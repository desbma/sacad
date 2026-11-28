//! Common HTTP code

use std::{
    collections::{HashMap, VecDeque, hash_map},
    io::Write,
    iter::repeat_n,
    num::NonZeroUsize,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
    time::Duration,
};

use anyhow::Context as _;
use backon::Retryable as _;
use cache::Cache;
use const_format::formatcp;
use futures_util::StreamExt as _;
use itertools::Itertools as _;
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

/// Default total timeout of a request
// Slow servers like Cover Art Archive can take 15 s to answer, and Linux retransmits a lost TCP SYN at 15 s
const REQUEST_TIMEOUT: Duration = Duration::from_secs(16);

/// Maximum retry count for a timed out request
const MAX_TIMEOUT_RETRIES: usize = 2;

/// Cache for a source API responses
type ApiCache = Cache<cache::Lz4Compressor>;
/// Cache for thumbnails
type ThumbnailCache = Cache<cache::NullCompressor>;

/// Per source HTTP interface
pub(crate) struct SourceHttpClient {
    /// Source this client sends requests for
    source_name: SourceName,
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
        source_name: SourceName,
        source: &dyn Source,
        rate_limit: Arc<RateLimitWindow>,
        api_cache: Arc<ApiCache>,
        thumbnail_cache: Arc<ThumbnailCache>,
    ) -> anyhow::Result<Self> {
        let client = reqwest::Client::builder()
            .user_agent(source.user_agent())
            .timeout(REQUEST_TIMEOUT)
            .default_headers(source.common_headers())
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self {
            source_name,
            client,
            api_cache,
            thumbnail_cache,
            rate_limit,
        })
    }

    /// Get or create the process-wide HTTP client for `source_name`.
    /// An existing client is returned without using `cache_dir`
    pub(crate) fn get(source_name: SourceName, cache_dir: &Path) -> anyhow::Result<Arc<Self>> {
        if let Some(client) = SOURCE_CLIENTS.read().get(&source_name) {
            return Ok(Arc::clone(client));
        }

        let mut clients = SOURCE_CLIENTS.write();
        let client = match clients.entry(source_name) {
            // Another thread added the client after our check with the read lock
            hash_map::Entry::Occupied(entry) => entry.into_mut(),
            hash_map::Entry::Vacant(entry) => {
                let source: Box<dyn Source> = (&source_name).into();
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
                    source_name,
                    &*source,
                    Arc::new(RateLimitWindow::new(&source.rate_limit())?),
                    api_cache,
                    thumbnail_cache,
                )?))
            }
        };
        Ok(Arc::clone(client))
    }

    /// Create a new HTTP client sharing this client's caches and rate limit
    #[cfg(test)]
    pub(crate) fn isolated(&self) -> anyhow::Result<Self> {
        let source: Box<dyn Source> = (&self.source_name).into();
        Self::new(
            self.source_name,
            &*source,
            Arc::clone(&self.rate_limit),
            Arc::clone(&self.api_cache),
            Arc::clone(&self.thumbnail_cache),
        )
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

    /// Get and parse the response for URL from cache or network, caching only parseable ones
    async fn get_api<R>(
        &self,
        url: Url,
        parse: impl FnOnce(&[u8]) -> anyhow::Result<R>,
    ) -> anyhow::Result<R> {
        log::trace!("GET {url}");
        let cache_key = url.as_str();
        if let Some(cache_hit) = self
            .api_cache
            .get(cache_key)
            .with_context(|| format!("Cache retrieval failed for key {cache_key:?}"))?
        {
            log::trace!("Cache hit for key {cache_key:?}");
            return parse(&cache_hit);
        }
        let fetch = async || {
            self.wait().await;
            self.client
                .get(url.clone())
                .send()
                .await?
                .error_for_status()?
                .bytes()
                .await
        };
        let mut timeout_delays = repeat_n(Duration::ZERO, MAX_TIMEOUT_RETRIES);
        // Retry transient failures with exponential backoff
        let data = fetch
            .retry(
                backon::ExponentialBuilder::default()
                    .with_jitter()
                    .with_factor(1.5)
                    .with_min_delay(Duration::from_secs(1))
                    .with_max_delay(Duration::from_secs(10))
                    .with_max_times(10),
            )
            .adjust(|err, delay| match err.status() {
                // Skip the backoff after a timeout because the request has already waited
                _ if err.is_timeout() => delay.and(timeout_delays.next()),
                _ if err.is_connect() => delay,
                Some(StatusCode::SERVICE_UNAVAILABLE | StatusCode::TOO_MANY_REQUESTS) => delay,
                Some(_) | None => None,
            })
            .notify(|err, dur: Duration| {
                log::warn!(
                    "Request to {source_name} failed: {err}; retrying in {ms}ms",
                    source_name = self.source_name,
                    err = anyhow::Chain::new(err).join(": "),
                    ms = dur.as_millis()
                );
            })
            .await
            .with_context(|| format!("HTTP error for URL {cache_key:?}"))?;
        let r = parse(&data)?;
        self.api_cache.set(cache_key, &data)?;
        Ok(r)
    }

    /// Send a GET request to URL or get it from cache, parse response as JSON
    pub(crate) async fn get_json<R>(&self, url: Url) -> anyhow::Result<R>
    where
        R: serde::de::DeserializeOwned,
    {
        self.get_api(url, |data| {
            log::trace!("{}", String::from_utf8_lossy(data));
            Ok(serde_json::from_slice(data)?)
        })
        .await
    }

    /// Send a GET request to URL or get it from cache, parse response as XML
    pub(crate) async fn get_xml<R>(&self, url: Url) -> anyhow::Result<R>
    where
        R: serde::de::DeserializeOwned,
    {
        self.get_api(url, |data| {
            let data_s = str::from_utf8(data).context("Failed to decode string")?;
            log::trace!("{data_s}");
            Ok(quick_xml::de::from_str(data_s)?)
        })
        .await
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
    use std::{
        io::{self, BufRead as _},
        iter,
        net::TcpListener,
        thread,
    };

    use tokio::time;

    use super::*;
    use crate::source::tests::TEST_CACHE_DIR;

    /// Build a Cover Art Archive client with the shared test caches and its own rate limit
    fn test_http(rate_limit: &RateLimit) -> SourceHttpClient {
        SourceHttpClient {
            rate_limit: Arc::new(RateLimitWindow::new(rate_limit).unwrap()),
            ..SourceHttpClient::get(SourceName::CoverArtArchive, TEST_CACHE_DIR.path())
                .unwrap()
                .isolated()
                .unwrap()
        }
    }

    /// Bind a loopback listener and build its request URL
    fn bind_test_server(path: &str) -> (TcpListener, Url) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let url = Url::parse(&format!("http://{addr}/{path}")).unwrap();
        (listener, url)
    }

    /// Answer successive requests on `listener` with `responses`, from a new thread
    fn spawn_test_server<const N: usize>(
        listener: TcpListener,
        responses: [(StatusCode, &'static str); N],
    ) -> thread::JoinHandle<()> {
        thread::spawn(move || {
            for (status, body) in responses {
                let (mut stream, _) = listener.accept().unwrap();
                // Consume the request headers before answering
                let mut reader = io::BufReader::new(&stream);
                while reader.skip_until(b'\n').unwrap() > 2 {}
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n{body}",
                    len = body.len()
                )
                .unwrap();
            }
        })
    }

    /// Check `get_json` retries after a backoff when the server first answers with `status`, and caches the response
    async fn assert_get_json_retries_with_backoff(status: StatusCode) {
        let _ = simple_logger::init_with_env();
        let (listener, url) = bind_test_server(status.as_str());
        let server = spawn_test_server(listener, [(status, ""), (StatusCode::OK, "{}")]);
        let http = test_http(&RateLimit::requests_per(1, Duration::ZERO));

        let start = Instant::now();
        let json: serde_json::Value = http.get_json(url.clone()).await.unwrap();
        let elapsed = start.elapsed();

        server.join().unwrap();
        assert_eq!(json, serde_json::json!({}));
        assert!(elapsed >= Duration::from_secs(1));
        // The server is gone, so only the cache can answer
        let cached: serde_json::Value = http.get_json(url).await.unwrap();
        assert_eq!(cached, json);
    }

    /// Check `get_json` retries timed out requests without backoff, taking `expected_secs` under `rate_limit`
    async fn assert_get_json_retries_timeout(rate_limit: &RateLimit, expected_secs: u64) {
        let _ = simple_logger::init_with_env();
        // Leave connections queued until the HTTP requests time out
        let (listener, url) = bind_test_server("timeout");
        let http = test_http(rate_limit);

        let start = Instant::now();
        let err = http.get_json::<serde_json::Value>(url).await.unwrap_err();
        let elapsed = start.elapsed();

        listener.set_nonblocking(true).unwrap();
        let connection_count = iter::from_fn(|| listener.accept().ok()).count();
        assert!(err.downcast_ref::<reqwest::Error>().unwrap().is_timeout());
        assert_eq!(connection_count, 3);
        assert_eq!(elapsed.as_secs(), expected_secs);
    }

    #[test]
    fn get_shares_client() {
        let http1 =
            SourceHttpClient::get(SourceName::CoverArtArchive, TEST_CACHE_DIR.path()).unwrap();
        let http2 =
            SourceHttpClient::get(SourceName::CoverArtArchive, TEST_CACHE_DIR.path()).unwrap();
        assert!(Arc::ptr_eq(&http1, &http2));
    }

    #[test]
    fn isolated_shares_rate_limit() {
        let http =
            SourceHttpClient::get(SourceName::CoverArtArchive, TEST_CACHE_DIR.path()).unwrap();
        let isolated = http.isolated().unwrap();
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
        let (listener, url) = bind_test_server("cover.jpg");
        let server = spawn_test_server(listener, [(StatusCode::OK, "")]);
        let http = test_http(&RateLimit::requests_per(1, Duration::from_hours(1)));

        http.download_cover(url, Vec::new()).await.unwrap();
        server.join().unwrap();

        assert_eq!(http.rate_limit.wait_for(), None);
    }

    #[tokio::test(start_paused = true)]
    async fn get_json_retries_timeout_without_delay() {
        assert_get_json_retries_timeout(&RateLimit::requests_per(1, Duration::ZERO), 48).await;
    }

    #[tokio::test(start_paused = true)]
    async fn get_json_retries_timeout_within_rate_limit() {
        assert_get_json_retries_timeout(&RateLimit::requests_per(1, Duration::from_secs(20)), 56)
            .await;
    }

    #[tokio::test]
    async fn get_json_does_not_retry_not_found() {
        let (listener, url) = bind_test_server("404");
        let server = spawn_test_server(listener, [(StatusCode::NOT_FOUND, "")]);
        let http = test_http(&RateLimit::requests_per(1, Duration::ZERO));

        let err = http.get_json::<serde_json::Value>(url).await.unwrap_err();
        server.join().unwrap();

        assert_eq!(status(&err), Some(StatusCode::NOT_FOUND));
    }

    #[tokio::test]
    async fn get_json_does_not_cache_unparseable_response() {
        let (listener, url) = bind_test_server("unparseable");
        let server = spawn_test_server(listener, [(StatusCode::OK, "{}"), (StatusCode::OK, "[1]")]);
        let http = test_http(&RateLimit::requests_per(1, Duration::ZERO));

        http.get_json::<Vec<u32>>(url.clone()).await.unwrap_err();
        let json: Vec<u32> = http.get_json(url).await.unwrap();
        server.join().unwrap();

        assert_eq!(json, vec![1]);
    }

    #[tokio::test]
    async fn get_json_retries_unavailable_with_backoff() {
        assert_get_json_retries_with_backoff(StatusCode::SERVICE_UNAVAILABLE).await;
    }

    #[tokio::test]
    async fn get_json_retries_too_many_requests_with_backoff() {
        assert_get_json_retries_with_backoff(StatusCode::TOO_MANY_REQUESTS).await;
    }
}
