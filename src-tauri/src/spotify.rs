//! Thin Spotify Web API client: token refresh, retries and the few endpoints we use.

use std::path::PathBuf;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use tokio::sync::Mutex;

use crate::auth::{self, Tokens};
use crate::error::{AppError, AppResult};

const API: &str = "https://api.spotify.com/v1";

pub struct Spotify {
    pub http: reqwest::Client,
    tokens: Mutex<Option<Tokens>>,
    token_path: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: String,
    pub display_name: String,
    pub avatar: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub owner_id: String,
    pub owner_name: String,
    /// Small-ish image for the grid.
    pub thumb: Option<String>,
    /// Every image URL the API gave us; the downloader upgrades from these.
    pub images: Vec<String>,
    pub tracks: Option<u64>,
    pub public: Option<bool>,
    pub collaborative: bool,
    /// True when the playlist belongs to the user being browsed.
    pub owned: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Library {
    pub user_id: String,
    pub display_name: String,
    pub playlists: Vec<Playlist>,
}

impl Spotify {
    pub fn new(token_path: PathBuf) -> Self {
        let http = reqwest::Client::builder()
            .user_agent(concat!("Spotiscraper/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(60))
            .build()
            .expect("http client");
        let tokens = auth::load(&token_path);
        Self { http, tokens: Mutex::new(tokens), token_path }
    }

    pub async fn has_session(&self) -> bool {
        self.tokens.lock().await.is_some()
    }

    pub async fn set_tokens(&self, t: Tokens) -> AppResult<()> {
        auth::save(&self.token_path, &t)?;
        *self.tokens.lock().await = Some(t);
        Ok(())
    }

    pub async fn logout(&self) {
        auth::clear(&self.token_path);
        *self.tokens.lock().await = None;
    }

    async fn access_token(&self, force_refresh: bool) -> AppResult<String> {
        let mut guard = self.tokens.lock().await;
        let tokens = guard.as_ref().ok_or_else(|| AppError::new("NOT_LOGGED_IN", "no session"))?;
        if force_refresh || tokens.is_expired() {
            match auth::refresh(&self.http, tokens).await {
                Ok(fresh) => {
                    let _ = auth::save(&self.token_path, &fresh);
                    *guard = Some(fresh);
                }
                Err(e) if e.code == "AUTH_FAILED" => {
                    // Refresh token revoked or expired: force a new login.
                    auth::clear(&self.token_path);
                    *guard = None;
                    return Err(AppError::new("NOT_LOGGED_IN", e.message));
                }
                Err(e) => return Err(e),
            }
        }
        Ok(guard.as_ref().unwrap().access_token.clone())
    }

    pub async fn has_scope(&self, scope: &str) -> bool {
        self.tokens.lock().await.as_ref().is_some_and(|t| t.has_scope(scope))
    }

    pub async fn get(&self, url: &str) -> AppResult<Value> {
        self.request(reqwest::Method::GET, url, None).await
    }

    /// Authenticated request with one forced refresh on 401 and polite waits on 429.
    /// Empty success bodies come back as `Value::Null`.
    async fn request(&self, method: reqwest::Method, url: &str, body: Option<&Value>) -> AppResult<Value> {
        let mut refreshed = false;
        let mut attempts = 0;
        loop {
            attempts += 1;
            let token = self.access_token(false).await?;
            let mut req = self.http.request(method.clone(), url).bearer_auth(token);
            if let Some(b) = body {
                req = req.json(b);
            }
            let resp = req.send().await?;
            let status = resp.status().as_u16();
            match status {
                200..=299 => {
                    let bytes = resp.bytes().await?;
                    return Ok(serde_json::from_slice(&bytes).unwrap_or(Value::Null));
                }
                401 if !refreshed => {
                    refreshed = true;
                    self.access_token(true).await?;
                }
                429 | 500 | 502 | 503 | 504 if attempts < 5 => {
                    let wait = resp
                        .headers()
                        .get("retry-after")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|v| v.parse::<u64>().ok())
                        .unwrap_or(attempts as u64 * 2)
                        .min(30);
                    tokio::time::sleep(Duration::from_secs(wait.max(1))).await;
                }
                _ => {
                    let body = resp.text().await.unwrap_or_default();
                    let msg = serde_json::from_str::<Value>(&body)
                        .ok()
                        .and_then(|v| v.pointer("/error/message").and_then(Value::as_str).map(str::to_owned))
                        .unwrap_or(body);
                    let code = match status {
                        401 => "NOT_LOGGED_IN",
                        403 => "FORBIDDEN",
                        404 => "NOT_FOUND",
                        429 => "RATE_LIMITED",
                        _ => "API",
                    };
                    return Err(AppError::new(code, format!("HTTP {status}: {msg}")));
                }
            }
        }
    }

    pub async fn me(&self) -> AppResult<User> {
        let v = self.get(&format!("{API}/me")).await?;
        Ok(User {
            id: str_of(&v, "id"),
            display_name: v.get("display_name").and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned).unwrap_or_else(|| str_of(&v, "id")),
            avatar: pick_image(v.get("images"), 160),
        })
    }

    /// Follows `next` links until the list is exhausted.
    async fn paged(&self, first: String) -> AppResult<Vec<Value>> {
        let mut out = Vec::new();
        let mut next = Some(first);
        while let Some(url) = next {
            let page = self.get(&url).await?;
            if let Some(items) = page.get("items").and_then(Value::as_array) {
                out.extend(items.iter().filter(|v| !v.is_null()).cloned());
            }
            next = page.get("next").and_then(Value::as_str).map(str::to_owned);
        }
        Ok(out)
    }

    pub async fn my_library(&self) -> AppResult<Library> {
        let me = self.me().await?;
        let items = self.paged(format!("{API}/me/playlists?limit=50")).await?;
        let playlists = items.iter().map(|p| to_playlist(p, &me.id)).collect();
        Ok(Library { user_id: me.id, display_name: me.display_name, playlists })
    }

    /// Public playlists of another user. Spotify removed this endpoint for new
    /// Development Mode apps in Feb 2026, so a 403/404 is reported as PROFILE_UNAVAILABLE.
    pub async fn user_library(&self, user_id: &str) -> AppResult<Library> {
        let me = self.me().await?;
        if me.id == user_id {
            return self.my_library().await;
        }
        let enc = percent_encoding::utf8_percent_encode(user_id, percent_encoding::NON_ALPHANUMERIC);
        let items = self
            .paged(format!("{API}/users/{enc}/playlists?limit=50"))
            .await
            .map_err(|e| match e.code {
                "FORBIDDEN" | "NOT_FOUND" => AppError::new("PROFILE_UNAVAILABLE", e.message),
                _ => e,
            })?;
        let playlists: Vec<Playlist> = items.iter().map(|p| to_playlist(p, user_id)).collect();
        let display_name = playlists
            .iter()
            .find(|p| p.owned)
            .map(|p| p.owner_name.clone())
            .unwrap_or_else(|| user_id.to_owned());
        Ok(Library { user_id: user_id.to_owned(), display_name, playlists })
    }

    /// Change Playlist Details. Spotify only allows this on playlists the user owns.
    pub async fn set_public(&self, id: &str, public: bool) -> AppResult<()> {
        let body = serde_json::json!({ "public": public });
        self.request(reqwest::Method::PUT, &format!("{API}/playlists/{id}"), Some(&body)).await?;
        Ok(())
    }

    /// The real `public` flag. The list endpoint (/me/playlists) is known to
    /// report it unreliably, while the single-playlist endpoint is accurate.
    pub async fn is_public(&self, id: &str) -> AppResult<Option<bool>> {
        let v = self.get(&format!("{API}/playlists/{id}?fields=public")).await?;
        Ok(v.get("public").and_then(Value::as_bool))
    }

    pub async fn playlist(&self, id: &str) -> AppResult<Playlist> {
        let v = self.get(&format!("{API}/playlists/{id}")).await?;
        let owner = v.pointer("/owner/id").and_then(Value::as_str).unwrap_or_default().to_owned();
        Ok(to_playlist(&v, &owner))
    }
}

fn str_of(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or_default().to_owned()
}

/// Picks the smallest image at least `min` px wide (falls back to the largest).
fn pick_image(images: Option<&Value>, min: u64) -> Option<String> {
    let arr = images?.as_array()?;
    let mut list: Vec<(u64, &str)> = arr
        .iter()
        .filter_map(|i| Some((i.get("width").and_then(Value::as_u64).unwrap_or(640), i.get("url")?.as_str()?)))
        .collect();
    list.sort_by_key(|(w, _)| *w);
    list.iter().find(|(w, _)| *w >= min).or(list.last()).map(|(_, u)| u.to_string())
}

fn to_playlist(p: &Value, owner_ref: &str) -> Playlist {
    let owner_id = p.pointer("/owner/id").and_then(Value::as_str).unwrap_or_default().to_owned();
    let owner_name = p
        .pointer("/owner/display_name")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| owner_id.clone());
    let images = p
        .get("images")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|i| i.get("url")?.as_str().map(str::to_owned)).collect())
        .unwrap_or_default();
    // Spotify renamed `tracks` to `items` in 2026; accept both.
    let tracks = p
        .get("items")
        .or_else(|| p.get("tracks"))
        .and_then(|t| t.get("total"))
        .and_then(Value::as_u64);
    Playlist {
        id: str_of(p, "id"),
        name: str_of(p, "name"),
        owned: owner_id == owner_ref,
        owner_id,
        owner_name,
        thumb: pick_image(p.get("images"), 300),
        images,
        tracks,
        public: p.get("public").and_then(Value::as_bool),
        collaborative: p.get("collaborative").and_then(Value::as_bool).unwrap_or(false),
    }
}
