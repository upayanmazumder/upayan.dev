use serde::Serialize;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::sync::Mutex;

/// Top artists and tracks change slowly; refreshing them hourly keeps each live refresh to the two
/// player endpoints instead of eight calls, which stays well inside Spotify's rate limit.
const TOP_TTL: Duration = Duration::from_secs(60 * 60);
/// Retry sooner when some top ranges failed.
const TOP_RETRY: Duration = Duration::from_secs(5 * 60);

const TOP_PATHS: [(&str, &str); 6] = [
    (
        "topArtistsShortTerm",
        "me/top/artists?time_range=short_term&limit=10",
    ),
    (
        "topTracksShortTerm",
        "me/top/tracks?time_range=short_term&limit=10",
    ),
    (
        "topArtistsMediumTerm",
        "me/top/artists?time_range=medium_term&limit=10",
    ),
    (
        "topTracksMediumTerm",
        "me/top/tracks?time_range=medium_term&limit=10",
    ),
    (
        "topArtistsLongTerm",
        "me/top/artists?time_range=long_term&limit=10",
    ),
    (
        "topTracksLongTerm",
        "me/top/tracks?time_range=long_term&limit=10",
    ),
];

pub struct Spotify {
    client: reqwest::Client,
    client_id: String,
    client_secret: String,
    refresh_token: String,
    api_base: String,
    token_url: String,
    token: Arc<Mutex<Option<CachedToken>>>,
    top: Mutex<Option<(Instant, Arc<TopItems>)>>,
}

struct CachedToken {
    value: String,
    expires_at: Instant,
}

#[derive(Default)]
struct TopItems {
    artists: Arc<BTreeMap<String, Vec<Artist>>>,
    tracks: Arc<BTreeMap<String, Vec<Track>>>,
    errors: BTreeMap<String, String>,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SpotifyStats {
    pub playback: Option<Playback>,
    pub recent: Option<Vec<RecentTrack>>,
    pub top_artists: Arc<BTreeMap<String, Vec<Artist>>>,
    pub top_tracks: Arc<BTreeMap<String, Vec<Track>>>,
    pub errors: BTreeMap<String, String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playback {
    pub is_playing: bool,
    pub item_type: Option<String>,
    /// Spotify's own timestamp: when the playback state last changed, not when it was read.
    pub timestamp: Option<i64>,
    /// Position in the track when this API read the player, at `fetched_at`.
    pub progress: Option<u64>,
    /// Unix milliseconds when this API read the player. Clients extrapolate `progress` from it,
    /// so cached copies of this payload still place the progress bar correctly.
    pub fetched_at: u64,
    pub track: Option<Track>,
    pub shuffle: Option<bool>,
    pub repeat: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub title: Option<String>,
    pub artists: Vec<String>,
    pub album: Option<String>,
    pub art: Option<String>,
    pub url: Option<String>,
    pub duration: Option<u64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentTrack {
    pub played_at: Option<String>,
    pub track: Track,
}

#[derive(Serialize, Clone)]
pub struct Artist {
    pub name: Option<String>,
    pub image: Option<String>,
    pub url: Option<String>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .try_into()
        .unwrap_or(u64::MAX)
}

impl Spotify {
    pub fn new(
        client: reqwest::Client,
        client_id: String,
        client_secret: String,
        refresh_token: String,
        api_base: String,
        token_url: String,
    ) -> Self {
        Self {
            client,
            client_id,
            client_secret,
            refresh_token,
            api_base,
            token_url,
            token: Arc::new(Mutex::new(None)),
            top: Mutex::new(None),
        }
    }

    async fn access_token(&self) -> Result<String, String> {
        let mut cache = self.token.lock().await;
        if let Some(token) = cache.as_ref()
            && Instant::now() < token.expires_at
        {
            return Ok(token.value.clone());
        }
        let response = self
            .client
            .post(&self.token_url)
            .basic_auth(&self.client_id, Some(&self.client_secret))
            .form(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", self.refresh_token.as_str()),
            ])
            .send()
            .await
            .map_err(|_| "Spotify token request failed".to_string())?;
        if !response.status().is_success() {
            return Err("Spotify token refresh failed".into());
        }
        let body: Value = response
            .json()
            .await
            .map_err(|_| "Spotify token response invalid".to_string())?;
        let value = body
            .get("access_token")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or("Spotify token response invalid")?
            .to_owned();
        let seconds = body
            .get("expires_in")
            .and_then(Value::as_u64)
            .filter(|s| *s > 0)
            .ok_or("Spotify token response invalid")?;
        let lifetime = seconds.saturating_sub(60).max(1);
        *cache = Some(CachedToken {
            value: value.clone(),
            expires_at: Instant::now() + Duration::from_secs(lifetime),
        });
        Ok(value)
    }

    async fn get(&self, token: &str, path: &str) -> Result<Option<Value>, String> {
        let url = format!("{}/{}", self.api_base.trim_end_matches('/'), path);
        let response = self
            .client
            .get(url)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|_| "Spotify endpoint unavailable".to_string())?;
        if response.status() == reqwest::StatusCode::NO_CONTENT {
            return Ok(None);
        }
        if !response.status().is_success() {
            return Err("Spotify endpoint failed".into());
        }
        response
            .json()
            .await
            .map(Some)
            .map_err(|_| "Spotify endpoint response invalid".into())
    }

    pub async fn fetch(&self) -> Result<SpotifyStats, String> {
        let token = self.access_token().await?;
        // `me/player` carries everything `me/player/currently-playing` does plus shuffle and repeat.
        let (player, recent, top) = tokio::join!(
            async {
                let result = self.get(&token, "me/player").await;
                (result, now_ms())
            },
            self.get(&token, "me/player/recently-played?limit=10"),
            self.top(&token),
        );
        let (player, fetched_at) = player;
        let mut stats = SpotifyStats {
            top_artists: top.artists.clone(),
            top_tracks: top.tracks.clone(),
            errors: top.errors.clone(),
            ..SpotifyStats::default()
        };
        match player {
            Err(message) => {
                stats.errors.insert("playback".into(), message);
            }
            // 204: no active device. Report "not playing" rather than nothing.
            Ok(state) => stats.playback = Some(playback(state.as_ref(), fetched_at)),
        }
        match recent {
            Err(message) => {
                stats.errors.insert("recent".into(), message);
            }
            Ok(value) => {
                stats.recent = Some(
                    value
                        .as_ref()
                        .map(items)
                        .unwrap_or_default()
                        .iter()
                        .filter_map(|entry| {
                            entry
                                .get("track")
                                .filter(|track| track.is_object())
                                .map(|track| RecentTrack {
                                    played_at: string(entry, "played_at"),
                                    track: track_summary(track),
                                })
                        })
                        .collect(),
                );
            }
        }
        if stats.playback.is_none()
            && stats.recent.is_none()
            && stats.top_artists.is_empty()
            && stats.top_tracks.is_empty()
        {
            return Err("Spotify endpoints unavailable".into());
        }
        Ok(stats)
    }

    /// Top artists and tracks, refreshed at most hourly. A range that fails keeps its previous
    /// items, so one bad refresh does not blank the lists.
    async fn top(&self, token: &str) -> Arc<TopItems> {
        let mut slot = self.top.lock().await;
        if let Some((at, items)) = slot.as_ref() {
            let ttl = if items.errors.is_empty() {
                TOP_TTL
            } else {
                TOP_RETRY
            };
            if at.elapsed() < ttl {
                return items.clone();
            }
        }
        let results = tokio::join!(
            self.get(token, TOP_PATHS[0].1),
            self.get(token, TOP_PATHS[1].1),
            self.get(token, TOP_PATHS[2].1),
            self.get(token, TOP_PATHS[3].1),
            self.get(token, TOP_PATHS[4].1),
            self.get(token, TOP_PATHS[5].1),
        );
        let results = [
            results.0, results.1, results.2, results.3, results.4, results.5,
        ];
        let previous = slot.as_ref().map(|(_, items)| items.clone());
        let mut artists = previous
            .as_ref()
            .map(|items| items.artists.as_ref().clone())
            .unwrap_or_default();
        let mut tracks = previous
            .as_ref()
            .map(|items| items.tracks.as_ref().clone())
            .unwrap_or_default();
        let mut errors = BTreeMap::new();
        for ((key, _), result) in TOP_PATHS.iter().zip(results) {
            match result {
                Err(message) => {
                    errors.insert((*key).to_owned(), message);
                }
                Ok(value) => {
                    let list = value.as_ref().map(items).unwrap_or_default();
                    if key.starts_with("topArtists") {
                        artists.insert(
                            range(key).into(),
                            list.iter()
                                .map(|artist| Artist {
                                    name: string(artist, "name"),
                                    image: artist
                                        .get("images")
                                        .and_then(Value::as_array)
                                        .and_then(|images| images.first())
                                        .and_then(|image| string(image, "url")),
                                    url: spotify_url(artist),
                                })
                                .collect(),
                        );
                    } else {
                        tracks.insert(range(key).into(), list.iter().map(track_summary).collect());
                    }
                }
            }
        }
        let items = Arc::new(TopItems {
            artists: Arc::new(artists),
            tracks: Arc::new(tracks),
            errors,
        });
        *slot = Some((Instant::now(), items.clone()));
        items
    }
}

fn playback(state: Option<&Value>, fetched_at: u64) -> Playback {
    Playback {
        is_playing: state
            .and_then(|v| v.get("is_playing"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        item_type: state.and_then(|v| string(v, "currently_playing_type")),
        timestamp: state
            .and_then(|v| v.get("timestamp"))
            .and_then(Value::as_i64),
        progress: state
            .and_then(|v| v.get("progress_ms"))
            .and_then(Value::as_u64),
        fetched_at,
        track: state
            .and_then(|v| v.get("item"))
            .filter(|v| v.is_object())
            .map(track_summary),
        shuffle: state
            .and_then(|v| v.get("shuffle_state"))
            .and_then(Value::as_bool),
        repeat: state.and_then(|v| string(v, "repeat_state")),
    }
}

fn range(key: &str) -> &'static str {
    if key.ends_with("ShortTerm") {
        "short_term"
    } else if key.ends_with("MediumTerm") {
        "medium_term"
    } else {
        "long_term"
    }
}

fn items(value: &Value) -> &[Value] {
    value
        .get("items")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn string(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn spotify_url(value: &Value) -> Option<String> {
    value
        .get("external_urls")
        .and_then(|urls| string(urls, "spotify"))
}

fn track_summary(value: &Value) -> Track {
    Track {
        title: string(value, "name"),
        artists: value
            .get("artists")
            .and_then(Value::as_array)
            .map(|artists| {
                artists
                    .iter()
                    .filter_map(|artist| string(artist, "name"))
                    .collect()
            })
            .unwrap_or_default(),
        album: value.get("album").and_then(|album| string(album, "name")),
        art: value
            .get("album")
            .and_then(|album| album.get("images"))
            .and_then(Value::as_array)
            .and_then(|images| images.first())
            .and_then(|image| string(image, "url")),
        url: spotify_url(value),
        duration: value.get("duration_ms").and_then(Value::as_u64),
    }
}
