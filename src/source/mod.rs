//! Cover sources

mod coverartarchive;
mod deezer;
mod discogs;
mod itunes;
mod lastfm;

use std::{cmp, sync::Arc, time::Duration};

use reqwest::header::HeaderMap;
use unicode_normalization::UnicodeNormalization as _;

use crate::{
    cl::SourceName,
    cover::Cover,
    http::{self, SourceHttpClient},
    source::{
        coverartarchive::CoverArtArchive, deezer::Deezer, discogs::Discogs, itunes::Itunes,
        lastfm::LastFm,
    },
};

/// Duration after which source responses cache entries are evicted
pub(crate) const RESPONSE_MAX_AGE: Duration = Duration::from_hours(24 * 7); // One week

/// How precise/relevant are results from a source
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub(crate) struct Relevance {
    /// Is the source search fuzzy?
    fuzzy: bool,
    /// Does the source return only front covers?
    only_front_covers: bool,
    /// Can the source return unrelated pictures?
    unrelated_risk: bool,
}

impl Ord for Relevance {
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        match self.unrelated_risk.cmp(&other.unrelated_risk) {
            cmp::Ordering::Less => {
                return cmp::Ordering::Greater;
            }
            cmp::Ordering::Greater => {
                return cmp::Ordering::Less;
            }
            cmp::Ordering::Equal => {}
        }
        match self.only_front_covers.cmp(&other.only_front_covers) {
            cmp::Ordering::Equal => {}
            ord => {
                return ord;
            }
        }
        match self.fuzzy.cmp(&other.fuzzy) {
            cmp::Ordering::Less => cmp::Ordering::Greater,
            cmp::Ordering::Greater => cmp::Ordering::Less,
            cmp::Ordering::Equal => cmp::Ordering::Equal,
        }
    }
}

impl PartialOrd for Relevance {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Relevance {
    /// Return true if source results can only be the correct cover (but can be wrong size/format)
    pub(crate) fn is_reference(&self) -> bool {
        !self.fuzzy && self.only_front_covers && !self.unrelated_risk
    }

    #[cfg(test)]
    pub(crate) fn best() -> Self {
        Self {
            fuzzy: false,
            only_front_covers: true,
            unrelated_risk: false,
        }
    }

    #[cfg(test)]
    pub(crate) fn worst() -> Self {
        Self {
            fuzzy: true,
            only_front_covers: false,
            unrelated_risk: true,
        }
    }
}

/// Source error witht he source name for display
#[derive(thiserror::Error, Debug)]
#[error("Source {source} failed with error {err}")]
pub(crate) struct SourceError {
    /// Error
    #[source]
    pub err: anyhow::Error,
    /// Source name
    pub source: SourceName,
}

/// How to rate limit the requests sent by a source
pub(crate) struct RateLimit {
    /// Duration on which to apply the limit
    pub time: Duration,
    /// Maximum number of requests in any window of duration `time`
    pub max_count: usize,
}

impl RateLimit {
    /// Create a rate limit allowing `max_count` requests in any window of duration `time`
    pub(crate) const fn requests_per(max_count: usize, time: Duration) -> Self {
        Self { time, max_count }
    }
}

/// Cover source
#[async_trait::async_trait]
pub(crate) trait Source: Sync + Send {
    /// Search for a cover and return results
    async fn search(
        &self,
        artist: Option<&str>,
        album: &str,
        http: &Arc<SourceHttpClient>,
    ) -> anyhow::Result<Vec<Cover>>;

    /// Get user-agent to use for all requests
    fn user_agent(&self) -> &'static str {
        http::USER_AGENT
    }

    /// Get total timeout to use for all requests
    fn timeout(&self) -> Duration {
        Duration::from_secs(10)
    }

    /// Get HTTP headers to use for all requests
    fn common_headers(&self) -> HeaderMap {
        HeaderMap::new()
    }

    /// Get HTTP rate limiting strategy
    fn rate_limit(&self) -> RateLimit {
        RateLimit::requests_per(5, Duration::from_millis(500))
    }
}

impl From<&SourceName> for Box<dyn Source> {
    fn from(val: &SourceName) -> Self {
        match val {
            SourceName::CoverArtArchive => Box::new(CoverArtArchive),
            SourceName::Deezer => Box::new(Deezer),
            SourceName::Discogs => Box::new(Discogs),
            SourceName::Itunes => Box::new(Itunes),
            SourceName::LastFm => Box::new(LastFm),
        }
    }
}

/// Normalize string by lowercasing, removing accents, and folding typographic and compatibility characters
fn normalize<S>(s: S) -> String
where
    S: AsRef<str>,
{
    s.as_ref()
        .chars()
        // Map typographic punctuation to ASCII, which compatibility decomposition does not
        .map(|c| match c {
            // ‘ ’ ′
            '\u{2018}' | '\u{2019}' | '\u{2032}' => '\'',
            // “ ” ″
            '\u{201c}' | '\u{201d}' | '\u{2033}' => '"',
            // Hyphens and dashes up to em dash
            '\u{2010}'..='\u{2014}' => '-',
            c => c,
        })
        .nfkd()
        // Drop combining diacritical marks (accents)
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Quote string as a search query phrase, escaping quotes and backslashes
fn query_phrase(s: &str) -> String {
    let escaped = s.replace('\\', r"\\").replace('"', r#"\""#);
    format!("\"{escaped}\"")
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::LazyLock;

    use super::*;

    /// Shared transient cache directory for tests
    pub(crate) static TEST_CACHE_DIR: LazyLock<tempfile::TempDir> =
        LazyLock::new(|| tempfile::tempdir().unwrap());

    #[test]
    fn normalize() {
        assert_eq!(super::normalize("AÀh' JÉeêé"), "aah' jeeee");
        assert_ne!(super::normalize("사랑"), super::normalize("소리"));
        assert_ne!(super::normalize("कला"), super::normalize("कल"));
        assert_ne!(super::normalize("が"), super::normalize("か"));
        assert_eq!(super::normalize("JE\u{301}"), "je");
        assert_eq!(super::normalize("Guns N’ Roses"), "guns n' roses");
        assert_eq!(
            super::normalize("“Weird Al” Yankovic in 3‐D"),
            "\"weird al\" yankovic in 3-d"
        );
        assert_eq!(
            super::normalize("The 12″ Mixes – Vol. 1"),
            "the 12\" mixes - vol. 1"
        );
        assert_eq!(
            super::normalize("…And Justice for All"),
            "...and justice for all"
        );
    }

    #[test]
    fn query_phrase() {
        assert_eq!(
            super::query_phrase(r#"The 12" \o/\"#),
            r#""The 12\" \\o/\\""#
        );
    }

    /// Build an HTTP client with the source settings, sharing the source rate limit and the shared test cache
    pub(crate) fn test_http<S>(source: &S, source_name: SourceName) -> Arc<SourceHttpClient>
    where
        S: Source,
    {
        Arc::new(
            SourceHttpClient::get(source_name, source, TEST_CACHE_DIR.path())
                .unwrap()
                .isolated(source)
                .unwrap(),
        )
    }

    /// Build an HTTP client with the source settings, a given rate limit and the shared test cache
    pub(crate) fn test_http_with_rate_limit<S>(
        source: &S,
        source_name: SourceName,
        rate_limit: &RateLimit,
    ) -> Arc<SourceHttpClient>
    where
        S: Source,
    {
        Arc::new(
            SourceHttpClient::get(source_name, source, TEST_CACHE_DIR.path())
                .unwrap()
                .isolated(source)
                .unwrap()
                .with_rate_limit(rate_limit)
                .unwrap(),
        )
    }

    pub(crate) async fn source_has_results<S>(source: S, source_name: SourceName)
    where
        S: Source,
    {
        let http = test_http(&source, source_name);
        assert!(
            !source
                .search(Some("Michael Jackson"), "Thriller", &http)
                .await
                .unwrap()
                .is_empty(),
        );
        assert!(
            !source
                .search(Some("Björk"), "Vespertine", &http)
                .await
                .unwrap()
                .is_empty(),
        );
        assert!(
            !source
                .search(Some("AC/DC"), "Back in Black", &http)
                .await
                .unwrap()
                .is_empty(),
        );
    }

    pub(crate) async fn source_has_results_compilation<S>(source: S, source_name: SourceName)
    where
        S: Source,
    {
        let http = test_http(&source, source_name);
        assert!(
            !source
                .search(None, "Pulp Fiction", &http)
                .await
                .unwrap()
                .is_empty(),
        );
    }

    pub(crate) async fn source_has_results_korean<S>(source: S, source_name: SourceName)
    where
        S: Source,
    {
        let http = test_http(&source, source_name);
        assert!(
            !source
                .search(Some("IU"), "꽃갈피", &http)
                .await
                .unwrap()
                .is_empty(),
        );
    }

    pub(crate) async fn source_no_results<S>(source: S, source_name: SourceName)
    where
        S: Source,
    {
        let http = test_http(&source, source_name);
        assert!(
            source
                .search(Some("mlkjjkhjklhlkjhlk"), "mlkjjkhjklhlkjhlk", &http)
                .await
                .unwrap()
                .is_empty(),
        );
    }
}
