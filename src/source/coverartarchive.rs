//! Cover Art Archive cover source
//
// Searches releases via the `MusicBrainz` API, then fetches cover art from `coverartarchive.org`
// See: https://musicbrainz.org/doc/MusicBrainz_API and https://musicbrainz.org/doc/Cover_Art_Archive/API

use std::{sync::Arc, time::Duration};

use anyhow::Context as _;
use backon::Retryable as _;
use reqwest::{StatusCode, Url};

use crate::{
    cl::SourceName,
    cover::{Cover, Format, Metadata},
    http::{self, SourceHttpClient},
    source::{self, RateLimit, Source, normalize, query_phrase},
};

/// Cover Art Archive cover source
pub(crate) struct CoverArtArchive;

#[derive(serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
struct MusicBrainzReleaseSearchResponse {
    releases: Vec<MusicBrainzRelease>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
struct MusicBrainzRelease {
    id: String,
    title: String,
    artist_credit: Vec<ArtistCredit>,
}

impl MusicBrainzRelease {
    /// Check if the release is a fuzzy match (artist/album don't match exactly)
    fn is_fuzzy_match(&self, nartist: Option<&str>, nalbum: &str) -> bool {
        let release_album = normalize(&self.title);
        (release_album != nalbum)
            || nartist.is_some_and(|nartist| {
                !self
                    .artist_credit
                    .iter()
                    // Name as credited on the release, or canonical artist name
                    .flat_map(|c| [&c.name, &c.artist.name])
                    .map(normalize)
                    .any(|ac| ac == nartist)
            })
    }
}

#[derive(serde::Deserialize)]
struct ArtistCredit {
    name: String,
    artist: Artist,
}

#[derive(serde::Deserialize)]
struct Artist {
    name: String,
}

#[derive(serde::Deserialize)]
struct CoverArtResponse {
    images: Vec<CoverArtImage>,
}

#[derive(serde::Deserialize)]
struct CoverArtImage {
    image: String,
    front: bool,
    thumbnails: CoverArtThumbnails,
}

#[derive(serde::Deserialize)]
struct CoverArtThumbnails {
    #[serde(rename = "250")]
    small: Option<String>,
    #[serde(rename = "500")]
    medium: Option<String>,
    #[serde(rename = "1200")]
    large: Option<String>,
}

/// Getter function for thumbnail URL by size
type ThumbnailGetter = fn(&CoverArtThumbnails) -> Option<&String>;

/// Thumbnail sizes available from Cover Art Archive
const THUMBNAIL_SIZES: &[(u32, ThumbnailGetter)] = &[
    (250, |t| t.small.as_ref()),
    (500, |t| t.medium.as_ref()),
    (1200, |t| t.large.as_ref()),
];

/// Default relevance for Cover Art Archive covers
const COVERARTARCHIVE_RELEVANCE: source::Relevance = source::Relevance {
    fuzzy: false,
    only_front_covers: true,
    unrelated_risk: false,
};

#[async_trait::async_trait]
impl Source for CoverArtArchive {
    async fn search(
        &self,
        artist: Option<&str>,
        album: &str,
        http: &mut Arc<SourceHttpClient>,
    ) -> anyhow::Result<Vec<Cover>> {
        let nartist = artist.map(normalize);
        let nalbum = normalize(album);

        let releases = self.musicbrainz_releases(artist, album, http).await?;

        let mut results = Vec::new();
        for (rank, release) in releases.into_iter().enumerate() {
            let is_fuzzy = release.is_fuzzy_match(nartist.as_deref(), &nalbum);
            match self.release_covers(&release.id, rank, is_fuzzy, http).await {
                Ok(covers) => results.extend(covers),
                Err(err) => log::warn!(
                    "Failed to get covers for release {id:?}: {err:#}",
                    id = release.id
                ),
            }
        }

        Ok(results)
    }

    fn rate_limit(&self) -> Option<RateLimit> {
        // https://musicbrainz.org/doc/MusicBrainz_API/Rate_Limiting
        Some(RateLimit {
            time: Duration::from_secs(1),
            max_count: 1,
        })
    }
}

impl CoverArtArchive {
    /// Search for MB releases matching artist and album
    async fn musicbrainz_releases(
        &self,
        artist: Option<&str>,
        album: &str,
        http: &mut Arc<SourceHttpClient>,
    ) -> anyhow::Result<Vec<MusicBrainzRelease>> {
        // https://musicbrainz.org/doc/MusicBrainz_API/Search#Release
        let album_phrase = query_phrase(album);
        let query = if let Some(artist) = artist {
            format!(
                "artist:{artist_phrase} AND release:{album_phrase}",
                artist_phrase = query_phrase(artist)
            )
        } else {
            format!("release:{album_phrase}")
        };
        // Note: set a low result limit because following requests are slow due to rate limit
        // Note: pagination is also available
        let url_params = [("query", query.as_str()), ("limit", "8"), ("fmt", "json")];

        #[expect(clippy::unwrap_used)]
        let search_url =
            Url::parse_with_params("https://musicbrainz.org/ws/2/release", url_params).unwrap();

        let resp: MusicBrainzReleaseSearchResponse = self.get_json(http, search_url).await?;
        Ok(resp.releases)
    }

    /// Fetch cover art from Cover Art Archive for a given release MBID
    async fn release_covers(
        &self,
        mbid: &str,
        rank: usize,
        is_fuzzy: bool,
        http: &mut Arc<SourceHttpClient>,
    ) -> anyhow::Result<Vec<Cover>> {
        #[expect(clippy::unwrap_used)]
        let caa_url = Url::parse(&format!("https://coverartarchive.org/release/{mbid}")).unwrap();

        let resp: CoverArtResponse = match self.get_json(http, caa_url).await {
            Ok(resp) => resp,
            Err(err) if http::status(&err) == Some(StatusCode::NOT_FOUND) => {
                // API returns 404 for releases without artwork
                return Ok(vec![]);
            }
            Err(err) => return Err(err),
        };

        let mut covers = Vec::new();
        for image in resp.images.into_iter().filter(|img| img.front) {
            let thumbnails: Vec<_> = THUMBNAIL_SIZES
                .iter()
                .filter_map(|(size, thumbnail_url)| {
                    thumbnail_url(&image.thumbnails).map(|u| (size, u))
                })
                .filter_map(|(s, u)| u.parse::<Url>().ok().map(|u| (s, u)))
                .collect();
            let Some(thumbnail_url) = thumbnails
                .iter()
                .min_by_key(|(s, _u)| s)
                .map(|(_s, u)| u)
                .cloned()
            else {
                continue;
            };

            let relevance = source::Relevance {
                fuzzy: is_fuzzy,
                ..COVERARTARCHIVE_RELEVANCE
            };
            for (size, url) in thumbnails {
                covers.push(Cover {
                    url,
                    thumbnail_url: thumbnail_url.clone(),
                    size_px: Metadata::known((*size, *size)),
                    format: Metadata::known(Format::Jpeg),
                    source_name: SourceName::CoverArtArchive,
                    source_http: Arc::clone(http),
                    relevance: relevance.clone(),
                    rank,
                });
            }

            let main_url: Url = image.image.parse().context("Failed to parse image URL")?;
            covers.push(Cover {
                url: main_url,
                thumbnail_url,
                size_px: Metadata::uncertain((900, 900)),
                format: Metadata::uncertain(Format::Png),
                source_name: SourceName::CoverArtArchive,
                source_http: Arc::clone(http),
                relevance,
                rank,
            });
        }

        Ok(covers)
    }

    /// Fetch JSON from URL, with retries
    async fn get_json<R>(&self, http: &mut Arc<SourceHttpClient>, url: Url) -> anyhow::Result<R>
    where
        R: serde::de::DeserializeOwned + Send,
    {
        let fetch = || async { http.get_json(url.clone()).await };
        // Sometimes requests fail transiently, even if we respect rate limit
        // so add retry logic with exponential backoff
        fetch
            .retry(
                backon::ExponentialBuilder::default()
                    .with_jitter()
                    .with_factor(1.5)
                    .with_min_delay(Duration::from_secs(1))
                    .with_max_delay(Duration::from_secs(10))
                    .with_max_times(10),
            )
            .adjust(|err, delay| {
                let delay = delay?;
                let err = err.downcast_ref::<reqwest::Error>()?;
                // Skip the backoff after a timeout because the request has already waited
                if err.is_timeout() {
                    return Some(Duration::ZERO);
                }
                (err.is_connect() || err.status() == Some(StatusCode::SERVICE_UNAVAILABLE))
                    .then_some(delay)
            })
            .notify(|err, dur: Duration| {
                log::warn!(
                    "Cover Art archive request failed: {}\nretrying in {}ms",
                    err,
                    dur.as_millis()
                );
            })
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io::{self, BufRead as _, Write as _},
        iter,
        net::TcpListener,
        thread,
    };

    use tokio::time;

    use super::*;
    use crate::source::tests::{
        source_has_results, source_has_results_compilation, source_has_results_korean,
        source_no_results, test_http, test_http_with_rate_limit,
    };

    #[tokio::test]
    async fn has_results() {
        let _ = simple_logger::init_with_env();
        let source = CoverArtArchive;
        source_has_results(source, SourceName::CoverArtArchive).await;
    }

    #[tokio::test]
    async fn has_results_compilation() {
        let _ = simple_logger::init_with_env();
        let source = CoverArtArchive;
        source_has_results_compilation(source, SourceName::CoverArtArchive).await;
    }

    #[tokio::test]
    async fn has_results_korean() {
        let _ = simple_logger::init_with_env();
        let source = CoverArtArchive;
        source_has_results_korean(source, SourceName::CoverArtArchive).await;
    }

    #[tokio::test]
    async fn releases_quoted_album() {
        let _ = simple_logger::init_with_env();
        let source = CoverArtArchive;
        let mut http = test_http(&source, SourceName::CoverArtArchive);
        let releases = source
            .musicbrainz_releases(
                Some("Buddy Holly & The Crickets"),
                "The \"Chirping\" Crickets",
                &mut http,
            )
            .await
            .unwrap();
        assert!(!releases.is_empty());
        assert!(releases.iter().all(|r| r.title.contains("Chirping")));
    }

    #[test]
    fn release_is_fuzzy_match_canonical_artist() {
        let release = MusicBrainzRelease {
            id: String::new(),
            title: "Bridge Over Troubled Water".to_owned(),
            artist_credit: vec![ArtistCredit {
                name: "Simon and Garfunkel".to_owned(),
                artist: Artist {
                    name: "Simon & Garfunkel".to_owned(),
                },
            }],
        };
        assert!(!release.is_fuzzy_match(Some("simon & garfunkel"), "bridge over troubled water"));
    }

    #[tokio::test]
    async fn release_covers_not_found() {
        let _ = simple_logger::init_with_env();
        let source = CoverArtArchive;
        let mut http = test_http(&source, SourceName::CoverArtArchive);
        let covers = source
            .release_covers("00000000-0000-0000-0000-000000000000", 0, false, &mut http)
            .await
            .unwrap();
        assert!(covers.is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn get_json_retries_timeout_without_delay() {
        let _ = simple_logger::init_with_env();
        // Leave connections queued until the HTTP requests time out
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = Url::parse(&format!(
            "http://{addr}/timeout",
            addr = listener.local_addr().unwrap()
        ))
        .unwrap();
        let source = CoverArtArchive;
        let mut http = test_http_with_rate_limit(&source, SourceName::CoverArtArchive, None);

        let start = time::Instant::now();
        let err = source
            .get_json::<serde_json::Value>(&mut http, url)
            .await
            .unwrap_err();
        let elapsed = start.elapsed();

        listener.set_nonblocking(true).unwrap();
        let connection_count = iter::from_fn(|| listener.accept().ok()).count();
        assert!(err.downcast_ref::<reqwest::Error>().unwrap().is_timeout());
        assert_eq!(connection_count, 11);
        assert_eq!(elapsed.as_secs(), 110);
    }

    #[tokio::test]
    async fn get_json_retries_unavailable_with_backoff() {
        let _ = simple_logger::init_with_env();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = Url::parse(&format!(
            "http://{addr}/unavailable",
            addr = listener.local_addr().unwrap()
        ))
        .unwrap();
        let server = thread::spawn(move || {
            for response in [
                "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}",
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                // Consume the request headers before answering
                io::BufReader::new(&stream)
                    .lines()
                    .map(Result::unwrap)
                    .take_while(|line| !line.is_empty())
                    .for_each(drop);
                stream.write_all(response.as_bytes()).unwrap();
            }
        });
        let source = CoverArtArchive;
        let mut http = test_http_with_rate_limit(&source, SourceName::CoverArtArchive, None);

        let start = time::Instant::now();
        let json: serde_json::Value = source.get_json(&mut http, url).await.unwrap();
        let elapsed = start.elapsed();

        server.join().unwrap();
        assert_eq!(json, serde_json::json!({}));
        assert!(elapsed >= Duration::from_secs(1));
    }

    #[tokio::test]
    async fn has_no_results() {
        let _ = simple_logger::init_with_env();
        let source = CoverArtArchive;
        source_no_results(source, SourceName::CoverArtArchive).await;
    }
}
