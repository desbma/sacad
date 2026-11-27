//! Deezer cover source

use std::sync::Arc;

use anyhow::Context as _;
use reqwest::Url;

use crate::{
    cl::SourceName,
    cover::{Cover, Format, Metadata},
    http::SourceHttpClient,
    source::{self, Source, normalize},
};

/// Deezer cover source
pub(crate) struct Deezer;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Response {
    data: Vec<ResponseAlbum>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct ResponseArtist {
    name: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct ResponseAlbum {
    title: String,
    artist: ResponseArtist,
    cover_small: Option<String>,
    cover_medium: Option<String>,
    cover_big: Option<String>,
    cover_xl: Option<String>,
}

/// Cover sizes available from Deezer API
const COVER_SIZES: &[(&str, u32)] = &[
    ("cover_small", 56),
    ("cover_medium", 250),
    ("cover_big", 500),
    ("cover_xl", 1000),
];

/// Default relevance for Deezer covers
const DEEZER_RELEVANCE: source::Relevance = source::Relevance {
    fuzzy: false,
    only_front_covers: true,
    unrelated_risk: false,
};

impl ResponseAlbum {
    /// Get cover URL by size key
    fn cover_url(&self, key: &str) -> Option<&str> {
        match key {
            "cover_small" => self.cover_small.as_deref(),
            "cover_medium" => self.cover_medium.as_deref(),
            "cover_big" => self.cover_big.as_deref(),
            "cover_xl" => self.cover_xl.as_deref(),
            _ => None,
        }
    }

    /// Check if the album is a fuzzy match (artist/album don't match exactly)
    fn is_fuzzy_match(&self, nartist: Option<&str>, nalbum: &str) -> bool {
        nartist.is_some_and(|nartist| normalize(&self.artist.name) != nartist)
            || (normalize(&self.title) != nalbum)
    }
}

#[async_trait::async_trait]
impl Source for Deezer {
    async fn search(
        &self,
        artist: Option<&str>,
        album: &str,
        http: &mut Arc<SourceHttpClient>,
    ) -> anyhow::Result<Vec<Cover>> {
        let nartist = artist.map(normalize);
        let nalbum = normalize(album);
        // Deezer returns no or unrelated results for field-scoped queries
        let query = artist.map_or_else(|| album.to_owned(), |artist| format!("{artist} {album}"));
        let url_params = [("q", query.as_str()), ("order", "RANKING")];

        // Note: source has pagination but getting the first 25 seems enough
        #[expect(clippy::unwrap_used)]
        let search_url =
            Url::parse_with_params("https://api.deezer.com/search/album", url_params).unwrap();
        let resp: Response = http.get_json(search_url).await?;

        let mut results = Vec::new();
        for (rank, result) in resp.data.into_iter().enumerate() {
            let Some(thumbnail_url_str) = result.cover_small.as_deref() else {
                continue;
            };
            let thumbnail_url: Url = thumbnail_url_str
                .parse()
                .with_context(|| format!("Failed to parse thumbnail URL {thumbnail_url_str:?}"))?;

            for &(key, size) in COVER_SIZES {
                let Some(url_str) = result.cover_url(key) else {
                    continue;
                };
                let url: Url = url_str
                    .parse()
                    .with_context(|| format!("Failed to parse cover URL {url_str:?}"))?;

                let cover = Cover {
                    url,
                    thumbnail_url: thumbnail_url.clone(),
                    size_px: Metadata::known((size, size)),
                    format: Metadata::known(Format::Jpeg),
                    source_name: SourceName::Deezer,
                    source_http: Arc::clone(http),
                    relevance: source::Relevance {
                        fuzzy: result.is_fuzzy_match(nartist.as_deref(), &nalbum),
                        ..DEEZER_RELEVANCE
                    },
                    rank,
                };
                results.push(cover);
            }
        }

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::{
        source_has_results, source_has_results_compilation, source_has_results_korean,
        source_no_results, test_http,
    };

    #[tokio::test]
    async fn has_results() {
        let _ = simple_logger::init_with_env();
        let source = Deezer;
        source_has_results(source, SourceName::Deezer).await;
    }

    #[tokio::test]
    async fn has_results_compilation() {
        let _ = simple_logger::init_with_env();
        let source = Deezer;
        source_has_results_compilation(source, SourceName::Deezer).await;
    }

    #[tokio::test]
    async fn has_results_korean() {
        let _ = simple_logger::init_with_env();
        let source = Deezer;
        source_has_results_korean(source, SourceName::Deezer).await;
    }

    #[tokio::test]
    async fn has_exact_results() {
        let _ = simple_logger::init_with_env();
        let source = Deezer;
        let mut http = test_http(&source, SourceName::Deezer);
        for (artist, album) in [
            (Some("B.B. King"), "Live \"Now Appearing\" At Ole Miss"),
            (Some("Björk"), "Vespertine"),
            (Some("Queen"), "Jazz"),
            (None, "Pulp Fiction (Music From The Motion Picture)"),
        ] {
            assert!(
                source
                    .search(artist, album, &mut http)
                    .await
                    .unwrap()
                    .iter()
                    .any(|c| c.relevance.is_reference()),
            );
        }
    }

    #[test]
    fn album_is_fuzzy_match() {
        let album = |artist: &str, title: &str| ResponseAlbum {
            title: title.to_owned(),
            artist: ResponseArtist {
                name: artist.to_owned(),
            },
            cover_small: None,
            cover_medium: None,
            cover_big: None,
            cover_xl: None,
        };
        let albums = [
            album("Queen", "Jazz"),
            album("Jazz New York", "Jazz"),
            album("Queen", "New York Jazz"),
        ];
        assert_eq!(
            albums
                .iter()
                .map(|a| a.is_fuzzy_match(Some("queen"), "jazz"))
                .collect::<Vec<_>>(),
            [false, true, true]
        );
        assert_eq!(
            albums
                .iter()
                .map(|a| a.is_fuzzy_match(None, "jazz"))
                .collect::<Vec<_>>(),
            [false, false, true]
        );
    }

    #[tokio::test]
    async fn has_no_results() {
        let _ = simple_logger::init_with_env();
        let source = Deezer;
        source_no_results(source, SourceName::Deezer).await;
    }
}
