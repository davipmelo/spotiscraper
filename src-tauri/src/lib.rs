mod auth;
mod covers;
mod error;
mod parse;
mod spotify;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex as StdMutex;

use futures::StreamExt;
use serde::Serialize;
use tauri::{Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;
use tokio_util::sync::CancellationToken;

use covers::{Job, Progress};
use error::{AppError, AppResult};
use parse::{Kind, SpotifyRef};
use spotify::{Library, Playlist, Spotify, User};

struct AppState {
    spotify: Spotify,
    login_cancel: StdMutex<Option<CancellationToken>>,
    download_cancel: StdMutex<Option<CancellationToken>>,
}

// ---------- session ----------

#[tauri::command]
async fn session(state: State<'_, AppState>) -> AppResult<Option<User>> {
    if !state.spotify.has_session().await {
        return Ok(None);
    }
    match state.spotify.me().await {
        Ok(u) => Ok(Some(u)),
        Err(e) if e.code == "NOT_LOGGED_IN" => Ok(None),
        Err(e) => Err(e),
    }
}

#[tauri::command]
async fn login(app: tauri::AppHandle, state: State<'_, AppState>) -> AppResult<User> {
    let cancel = CancellationToken::new();
    if let Some(old) = state.login_cancel.lock().unwrap().replace(cancel.clone()) {
        old.cancel();
    }
    // Give a cancelled previous attempt a moment to release the port.
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    let opener = app.clone();
    let tokens = auth::login(&state.spotify.http, cancel, move |url| {
        opener
            .opener()
            .open_url(url, None::<&str>)
            .map_err(|e| AppError::new("BROWSER", e.to_string()))
    })
    .await?;
    state.spotify.set_tokens(tokens).await?;

    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
    state.spotify.me().await
}

#[tauri::command]
fn cancel_login(state: State<'_, AppState>) {
    if let Some(c) = state.login_cancel.lock().unwrap().take() {
        c.cancel();
    }
}

#[tauri::command]
async fn logout(state: State<'_, AppState>) -> AppResult<()> {
    state.spotify.logout().await;
    Ok(())
}

// ---------- browsing ----------

#[tauri::command]
async fn my_playlists(state: State<'_, AppState>) -> AppResult<Library> {
    state.spotify.my_library().await
}

async fn resolve_short_link(http: &reqwest::Client, input: &str) -> String {
    if !parse::is_short_link(input) {
        return input.to_owned();
    }
    let url = if input.contains("://") { input.trim().to_owned() } else { format!("https://{}", input.trim()) };
    match http.get(&url).send().await {
        Ok(r) => r.url().to_string(),
        Err(_) => input.to_owned(),
    }
}

#[tauri::command]
async fn user_playlists(state: State<'_, AppState>, input: String) -> AppResult<Library> {
    let input = resolve_short_link(&state.spotify.http, &input).await;
    match parse::parse(&input, Kind::User) {
        Some(SpotifyRef::User(id)) => state.spotify.user_library(&id).await,
        Some(SpotifyRef::Playlist(_)) => Err(AppError::new("IS_PLAYLIST_LINK", input)),
        None => Err(AppError::new("INVALID_INPUT", input)),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LinkResult {
    playlists: Vec<Playlist>,
    failed: Vec<String>,
}

#[tauri::command]
async fn playlists_from_links(state: State<'_, AppState>, inputs: Vec<String>) -> AppResult<LinkResult> {
    let mut ids = Vec::new();
    let mut failed = Vec::new();
    for raw in inputs.iter().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let resolved = resolve_short_link(&state.spotify.http, raw).await;
        match parse::parse(&resolved, Kind::Playlist) {
            Some(SpotifyRef::Playlist(id)) if !ids.contains(&id) => ids.push(id),
            Some(SpotifyRef::Playlist(_)) => {}
            _ => failed.push(raw.to_owned()),
        }
    }
    let spotify = &state.spotify;
    let futs: Vec<_> = ids
        .iter()
        .cloned()
        .map(|id| async move { spotify.playlist(&id).await })
        .collect();
    let results: Vec<AppResult<Playlist>> = futures::stream::iter(futs).buffered(4).collect().await;
    let mut playlists = Vec::new();
    for (id, r) in ids.iter().zip(results) {
        match r {
            Ok(p) => playlists.push(p),
            Err(e) if e.code == "NOT_LOGGED_IN" => return Err(e),
            Err(_) => failed.push(id.clone()),
        }
    }
    Ok(LinkResult { playlists, failed })
}

// ---------- visibility ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VisibilityResult {
    id: String,
    ok: bool,
    /// What Spotify reports after the change, read back from the playlist itself.
    actual: Option<bool>,
    error: Option<&'static str>,
}

#[tauri::command]
async fn set_visibility(state: State<'_, AppState>, ids: Vec<String>, public: bool) -> AppResult<Vec<VisibilityResult>> {
    // Sessions from before this feature lack the modify scopes: ask for a fresh login.
    let needed = if public { "playlist-modify-public" } else { "playlist-modify-private" };
    if !state.spotify.has_scope(needed).await {
        return Err(AppError::new("NEED_REAUTH", needed));
    }
    let spotify = &state.spotify;
    let futs: Vec<_> = ids
        .into_iter()
        .map(|id| async move {
            if let Err(e) = spotify.set_public(&id, public).await {
                return VisibilityResult { id, ok: false, actual: None, error: Some(e.code) };
            }
            // Spotify sometimes answers 200 without applying the change: verify.
            // A short pause gives its backend time to settle before reading back.
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            match spotify.is_public(&id).await {
                Ok(actual) if actual == Some(public) => VisibilityResult { id, ok: true, actual, error: None },
                Ok(actual) => VisibilityResult { id, ok: false, actual, error: Some("NOT_APPLIED") },
                Err(e) => VisibilityResult { id, ok: false, actual: None, error: Some(e.code) },
            }
        })
        .collect();
    let results: Vec<VisibilityResult> = futures::stream::iter(futs).buffered(3).collect().await;
    if let Some(r) = results.iter().find(|r| r.error == Some("NOT_LOGGED_IN")) {
        return Err(AppError::new("NOT_LOGGED_IN", r.id.clone()));
    }
    Ok(results)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ActualVisibility {
    id: String,
    public: Option<bool>,
}

/// Reads the real visibility of each playlist (the list endpoint can be wrong).
#[tauri::command]
async fn check_visibility(state: State<'_, AppState>, ids: Vec<String>) -> AppResult<Vec<ActualVisibility>> {
    let spotify = &state.spotify;
    let futs: Vec<_> = ids
        .into_iter()
        .map(|id| async move {
            let r = spotify.is_public(&id).await;
            (id, r)
        })
        .collect();
    let results: Vec<_> = futures::stream::iter(futs).buffered(4).collect().await;
    let mut out = Vec::new();
    for (id, r) in results {
        match r {
            Ok(public) => out.push(ActualVisibility { id, public }),
            Err(e) if e.code == "NOT_LOGGED_IN" => return Err(e),
            Err(_) => {}
        }
    }
    Ok(out)
}

// ---------- downloading ----------

#[tauri::command]
fn default_folder(app: tauri::AppHandle) -> String {
    let base = app
        .path()
        .picture_dir()
        .or_else(|_| app.path().download_dir())
        .or_else(|_| app.path().home_dir())
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("Spotiscraper").to_string_lossy().into_owned()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Summary {
    saved: usize,
    failed: usize,
    cancelled: bool,
    folder: String,
}

#[tauri::command]
async fn download_covers(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    jobs: Vec<Job>,
    folder: String,
) -> AppResult<Summary> {
    let dir = PathBuf::from(&folder);
    tokio::fs::create_dir_all(&dir).await?;

    let cancel = CancellationToken::new();
    if let Some(old) = state.download_cancel.lock().unwrap().replace(cancel.clone()) {
        old.cancel();
    }

    let mut taken = HashSet::new();
    let planned: Vec<(Job, PathBuf)> = jobs
        .into_iter()
        .map(|j| {
            let path = covers::unique_path(&dir, &covers::base_name(&j.user, &j.name), &mut taken);
            (j, path)
        })
        .collect();

    let http = state.spotify.http.clone();
    let results: Vec<bool> = futures::stream::iter(planned.into_iter().map(|(job, path)| {
        let http = http.clone();
        let app = app.clone();
        let cancel = cancel.clone();
        async move {
            if cancel.is_cancelled() {
                return false;
            }
            let _ = app.emit("cover-progress", Progress {
                id: job.id.clone(),
                status: "working",
                width: None,
                height: None,
                file: None,
                error: None,
            });
            let result = tokio::select! {
                _ = cancel.cancelled() => Err(AppError::new("CANCELLED", "")),
                r = covers::download_one(&http, &job, &path) => r,
            };
            let ok = result.is_ok();
            let p = match result {
                Ok((w, h)) => Progress {
                    id: job.id,
                    status: "done",
                    width: Some(w),
                    height: Some(h),
                    file: path.file_name().map(|f| f.to_string_lossy().into_owned()),
                    error: None,
                },
                Err(e) => Progress {
                    id: job.id,
                    status: if e.code == "CANCELLED" { "cancelled" } else { "error" },
                    width: None,
                    height: None,
                    file: None,
                    error: Some(e.code.to_owned()),
                },
            };
            let _ = app.emit("cover-progress", p);
            ok
        }
    }))
    .buffer_unordered(4)
    .collect()
    .await;

    let saved = results.iter().filter(|ok| **ok).count();
    Ok(Summary {
        saved,
        failed: results.len() - saved,
        cancelled: cancel.is_cancelled(),
        folder,
    })
}

#[tauri::command]
fn cancel_download(state: State<'_, AppState>) {
    if let Some(c) = state.download_cancel.lock().unwrap().take() {
        c.cancel();
    }
}

#[tauri::command]
fn open_folder(app: tauri::AppHandle, folder: String) -> AppResult<()> {
    std::fs::create_dir_all(&folder)?;
    app.opener()
        .open_path(folder, None::<&str>)
        .map_err(|e| AppError::new("IO", e.to_string()))
}

#[tauri::command]
fn open_url(app: tauri::AppHandle, url: String) -> AppResult<()> {
    if !(url.starts_with("https://")) {
        return Err(AppError::new("INVALID_INPUT", url));
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| AppError::new("BROWSER", e.to_string()))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let token_path = app.path().app_data_dir()?.join("session.json");
            app.manage(AppState {
                spotify: Spotify::new(token_path),
                login_cancel: StdMutex::new(None),
                download_cancel: StdMutex::new(None),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            session,
            login,
            cancel_login,
            logout,
            my_playlists,
            user_playlists,
            playlists_from_links,
            set_visibility,
            check_visibility,
            default_folder,
            download_covers,
            cancel_download,
            open_folder,
            open_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
