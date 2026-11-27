//! Itunes cover source

use std::{sync::Arc, time::Duration};

use anyhow::Context as _;
use futures::future;
use reqwest::Url;
use strum::IntoEnumIterator as _;

use crate::{
    cl::SourceName,
    cover::{self, Cover},
    http::SourceHttpClient,
    source::{self, RateLimit, Source, normalize},
};

/// Itunes cover source
pub(crate) struct Itunes;

#[derive(serde::Deserialize)]
struct Response {
    results: Vec<ResponseResult>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResponseResult {
    collection_name: String,
    artist_name: String,
    artwork_url_60: String,
}

/// Default relevance for Itunes covers
const ITUNES_RELEVANCE: source::Relevance = source::Relevance {
    fuzzy: false,
    only_front_covers: true,
    unrelated_risk: false,
};

#[async_trait::async_trait]
impl Source for Itunes {
    async fn search(
        &self,
        artist: Option<&str>,
        album: &str,
        http: &Arc<SourceHttpClient>,
    ) -> anyhow::Result<Vec<Cover>> {
        let nartist = artist.map(normalize);
        let nalbum = normalize(album);
        let url_term = if let Some(artist) = artist {
            format!("{artist} {album}")
        } else {
            album.to_owned()
        };
        let url_params = [("media", "music"), ("entity", "album"), ("term", &url_term)];
        #[expect(clippy::unwrap_used)] // base URL is absolute
        let search_url =
            Url::parse_with_params("https://itunes.apple.com/search", url_params).unwrap();
        let resp: Response = http.get_json(search_url).await?;
        // Build all candidate URLs for all matching results
        let mut candidates = Vec::new();
        for (rank, result) in resp
            .results
            .into_iter()
            .filter(|r| {
                (normalize(&r.collection_name).starts_with(&nalbum))
                    && nartist
                        .as_ref()
                        .is_none_or(|nartist| &normalize(&r.artist_name) == nartist)
            })
            .enumerate()
        {
            let thumbnail_url: Url = result
                .artwork_url_60
                .parse()
                .with_context(|| format!("Failed to parse URL {:?}", result.artwork_url_60))?;
            let base_url = result
                .artwork_url_60
                .rsplit_once('/')
                .ok_or_else(|| anyhow::anyhow!("Unable to build cover URL"))?
                .0;
            let is_fuzzy = normalize(&result.collection_name) != nalbum;
            for candidate_size in [5000, 1200, 600] {
                for candidate_format in cover::Format::iter() {
                    let candidate_url = format!(
                        "{}/{}x{}{}",
                        base_url,
                        candidate_size,
                        candidate_size,
                        match candidate_format {
                            cover::Format::Png => ".png",
                            cover::Format::Jpeg => "-100.jpg",
                        }
                    )
                    .parse::<Url>()
                    .context("Unable to build cover URL")?;
                    candidates.push((
                        candidate_url,
                        thumbnail_url.clone(),
                        candidate_size,
                        candidate_format,
                        is_fuzzy,
                        rank,
                    ));
                }
            }
        }

        // Probe all candidate URLs in parallel
        let probe_results = future::join_all(candidates.iter().map(|(url, ..)| {
            log::trace!("Probing URL {url}");
            http.head(url.clone())
        }))
        .await;

        let mut results = Vec::new();
        for (probe_result, (url, thumbnail_url, size, format, is_fuzzy, rank)) in
            probe_results.into_iter().zip(candidates)
        {
            if probe_result.with_context(|| format!("Unable to probe URL {url:?}"))? {
                results.push(Cover {
                    url,
                    thumbnail_url,
                    size_px: cover::Metadata::known((size, size)),
                    format: cover::Metadata::known(format),
                    source_name: SourceName::Itunes,
                    source_http: Arc::clone(http),
                    relevance: source::Relevance {
                        fuzzy: is_fuzzy,
                        ..ITUNES_RELEVANCE
                    },
                    rank,
                });
            }
        }
        Ok(results)
    }

    fn rate_limit(&self) -> RateLimit {
        // Apple documents an approximate Search API limit: https://performance-partners.apple.com/search-api
        RateLimit::requests_per(20, Duration::from_secs(60))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::{
        source_has_results, source_has_results_compilation, source_no_results, test_http,
    };

    #[tokio::test]
    async fn has_results() {
        let _ = simple_logger::init_with_env();
        let source = Itunes;
        source_has_results(source, SourceName::Itunes).await;
    }

    #[tokio::test]
    async fn has_results_compilation() {
        let _ = simple_logger::init_with_env();
        let source = Itunes;
        source_has_results_compilation(source, SourceName::Itunes).await;
    }

    #[tokio::test]
    async fn has_exact_result_japanese() {
        let _ = simple_logger::init_with_env();
        let source = Itunes;
        let http = test_http(&source, SourceName::Itunes);
        assert!(
            source
                .search(Some("Hikaru Utada"), "初恋", &http)
                .await
                .unwrap()
                .iter()
                .any(|c| c.relevance.is_reference()),
        );
    }

    #[tokio::test]
    async fn has_no_results() {
        let _ = simple_logger::init_with_env();
        let source = Itunes;
        source_no_results(source, SourceName::Itunes).await;
    }
}
