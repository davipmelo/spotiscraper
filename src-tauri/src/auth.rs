//! Spotify login via OAuth 2.0 Authorization Code + PKCE.
//!
//! PKCE means the app never needs a client secret: only the public Client ID
//! is embedded. The browser redirects back to a tiny one-shot HTTP server on
//! the loopback interface, which captures the authorization code.

use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::distributions::Alphanumeric;
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_util::sync::CancellationToken;

use crate::error::{AppError, AppResult};

pub const CLIENT_ID: &str = "b6f39a84da5c45a69cff5e793ed78f72";
pub const REDIRECT_PORT: u16 = 43821;
pub const REDIRECT_URI: &str = "http://127.0.0.1:43821/callback";
pub const SCOPES: &str =
    "playlist-read-private playlist-read-collaborative playlist-modify-public playlist-modify-private";
const TOKEN_URL: &str = "https://accounts.spotify.com/api/token";
const LOGIN_TIMEOUT: Duration = Duration::from_secs(5 * 60);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
    /// Unix seconds at which the access token expires.
    pub expires_at: u64,
    /// Space-separated scopes granted. Older sessions lack this field.
    #[serde(default)]
    pub scope: String,
}

impl Tokens {
    pub fn is_expired(&self) -> bool {
        now() + 60 >= self.expires_at
    }

    pub fn has_scope(&self, scope: &str) -> bool {
        self.scope.split_whitespace().any(|s| s == scope)
    }
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: u64,
    scope: Option<String>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn random_string(len: usize) -> String {
    rand::thread_rng().sample_iter(&Alphanumeric).take(len).map(char::from).collect()
}

fn pkce_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

pub fn authorize_url(state: &str, challenge: &str) -> String {
    let mut url = url::Url::parse("https://accounts.spotify.com/authorize").unwrap();
    url.query_pairs_mut()
        .append_pair("client_id", CLIENT_ID)
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", REDIRECT_URI)
        .append_pair("code_challenge_method", "S256")
        .append_pair("code_challenge", challenge)
        .append_pair("state", state)
        .append_pair("scope", SCOPES)
        .append_pair("show_dialog", "true");
    url.into()
}

/// Runs the whole login: opens the browser, waits for the redirect, exchanges the code.
pub async fn login(
    http: &reqwest::Client,
    cancel: CancellationToken,
    open_browser: impl FnOnce(String) -> AppResult<()>,
) -> AppResult<Tokens> {
    let listener = TcpListener::bind(("127.0.0.1", REDIRECT_PORT))
        .await
        .map_err(|e| AppError::new("PORT_IN_USE", e.to_string()))?;

    let verifier = random_string(96);
    let state = random_string(24);
    open_browser(authorize_url(&state, &pkce_challenge(&verifier)))?;

    let code = tokio::select! {
        _ = cancel.cancelled() => return Err(AppError::new("CANCELLED", "login cancelled")),
        _ = tokio::time::sleep(LOGIN_TIMEOUT) => return Err(AppError::new("TIMEOUT", "login timed out")),
        code = wait_for_code(&listener, &state) => code?,
    };

    let resp = http
        .post(TOKEN_URL)
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", REDIRECT_URI),
            ("client_id", CLIENT_ID),
            ("code_verifier", verifier.as_str()),
        ])
        .send()
        .await?;
    parse_token_response(resp, None, "").await
}

pub async fn refresh(http: &reqwest::Client, tokens: &Tokens) -> AppResult<Tokens> {
    let resp = http
        .post(TOKEN_URL)
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", tokens.refresh_token.as_str()),
            ("client_id", CLIENT_ID),
        ])
        .send()
        .await?;
    parse_token_response(resp, Some(&tokens.refresh_token), &tokens.scope).await
}

async fn parse_token_response(resp: reqwest::Response, old_refresh: Option<&str>, old_scope: &str) -> AppResult<Tokens> {
    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(AppError::new("AUTH_FAILED", format!("{status}: {body}")));
    }
    let t: TokenResponse = resp.json().await?;
    let refresh_token = t
        .refresh_token
        .or_else(|| old_refresh.map(str::to_owned))
        .ok_or_else(|| AppError::new("AUTH_FAILED", "missing refresh token"))?;
    let scope = t.scope.filter(|s| !s.is_empty()).unwrap_or_else(|| old_scope.to_owned());
    Ok(Tokens { access_token: t.access_token, refresh_token, expires_at: now() + t.expires_in, scope })
}

/// Accepts connections until one hits /callback; answers each with a small page.
async fn wait_for_code(listener: &TcpListener, expected_state: &str) -> AppResult<String> {
    loop {
        let (mut stream, _) = listener.accept().await?;
        let Some(path) = read_request_path(&mut stream).await else { continue };
        let url = match url::Url::parse(&format!("http://127.0.0.1{path}")) {
            Ok(u) => u,
            Err(_) => continue,
        };
        if url.path() != "/callback" {
            let _ = respond(&mut stream, "404 Not Found", "").await;
            continue;
        }
        let get = |k: &str| url.query_pairs().find(|(key, _)| key == k).map(|(_, v)| v.into_owned());

        if let Some(err) = get("error") {
            let _ = respond(&mut stream, "200 OK", &callback_page(false)).await;
            return Err(AppError::new("DENIED", err));
        }
        if get("state").as_deref() != Some(expected_state) {
            let _ = respond(&mut stream, "400 Bad Request", &callback_page(false)).await;
            return Err(AppError::new("STATE_MISMATCH", "OAuth state did not match"));
        }
        let Some(code) = get("code") else {
            let _ = respond(&mut stream, "400 Bad Request", &callback_page(false)).await;
            return Err(AppError::new("AUTH_FAILED", "no code in callback"));
        };
        let _ = respond(&mut stream, "200 OK", &callback_page(true)).await;
        return Ok(code);
    }
}

async fn read_request_path(stream: &mut TcpStream) -> Option<String> {
    let mut buf = Vec::with_capacity(2048);
    let mut chunk = [0u8; 1024];
    let read = async {
        while !buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() < 16 * 1024 {
            let n = stream.read(&mut chunk).await.ok()?;
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n]);
        }
        Some(())
    };
    tokio::time::timeout(Duration::from_secs(10), read).await.ok()??;
    let text = String::from_utf8_lossy(&buf);
    let mut parts = text.lines().next()?.split_whitespace();
    if parts.next()? != "GET" {
        return None;
    }
    parts.next().map(str::to_owned)
}

async fn respond(stream: &mut TcpStream, status: &str, body: &str) -> std::io::Result<()> {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(resp.as_bytes()).await?;
    stream.flush().await
}

fn callback_page(ok: bool) -> String {
    let (icon, color, pt, en) = if ok {
        ("&#10003;", "#3ddc84", "Tudo certo! Você já pode voltar ao Spotiscraper.", "All set! You can go back to Spotiscraper now.")
    } else {
        ("&#10005;", "#ff6b6b", "Não foi possível entrar. Volte ao Spotiscraper e tente de novo.", "Sign-in failed. Go back to Spotiscraper and try again.")
    };
    format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><title>Spotiscraper</title>
<meta name="viewport" content="width=device-width,initial-scale=1">
<style>
*{{box-sizing:border-box;margin:0}}
body{{min-height:100vh;display:grid;place-items:center;background:radial-gradient(1200px 600px at 50% -10%,#1d2a24 0%,#0b0b0f 60%);color:#f2f2f5;font-family:-apple-system,BlinkMacSystemFont,"SF Pro Text","Segoe UI Variable","Segoe UI",system-ui,sans-serif}}
.card{{text-align:center;padding:48px 56px;border-radius:24px;background:rgba(255,255,255,.04);border:1px solid rgba(255,255,255,.08);backdrop-filter:blur(20px);animation:pop .6s cubic-bezier(.2,1.4,.4,1) both}}
.icon{{width:72px;height:72px;margin:0 auto 20px;border-radius:50%;display:grid;place-items:center;font-size:34px;color:#0b0b0f;background:{color};box-shadow:0 0 40px {color}55}}
h1{{font-size:20px;font-weight:600;margin-bottom:8px}} p{{color:#9a9aa6;font-size:14px}}
@keyframes pop{{from{{opacity:0;transform:scale(.9) translateY(10px)}}to{{opacity:1;transform:none}}}}
</style></head><body><div class="card"><div class="icon">{icon}</div><h1>{pt}</h1><p>{en}</p></div>
<script>setTimeout(()=>window.close(),2500)</script></body></html>"#
    )
}

// ---------- persistence ----------

pub fn load(path: &PathBuf) -> Option<Tokens> {
    let data = std::fs::read(path).ok()?;
    serde_json::from_slice(&data).ok()
}

pub fn save(path: &PathBuf, tokens: &Tokens) -> AppResult<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, serde_json::to_vec(tokens).unwrap())?;
    Ok(())
}

pub fn clear(path: &PathBuf) {
    let _ = std::fs::remove_file(path);
}
