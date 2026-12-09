//! Finds the largest version of a cover on Spotify's CDN and saves it.
//!
//! Spotify image IDs are 40 hex chars: an 8-char image family, an 8-char size
//! code and a 24-char hash. The Web API only hands out the 640px code, but the
//! CDN serves larger renditions of the same hash under other size codes
//! (e.g. editorial covers at 1280px, album art at up to 1500px+). Mosaic covers
//! (the 2×2 grids) render at 1280 when asked. We try every known variant and
//! keep whichever decodes to the most pixels.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use futures::future::join_all;
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

/// Size codes seen on i.scdn.co, roughly biggest first.
const SIZE_CODES: &[&str] = &["000082c1", "00000004", "0000b273", "00000003", "0000bebb", "0000c9b5"];
const MOSAIC_SIZES: &[&str] = &["1280", "640"];

pub struct Cover {
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

fn candidates(api_urls: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for raw in api_urls {
        let Ok(url) = url::Url::parse(raw) else { continue };
        let host = url.host_str().unwrap_or_default().to_owned();
        let segs: Vec<&str> = url.path_segments().map(|s| s.collect()).unwrap_or_default();

        if host == "mosaic.scdn.co" && segs.len() >= 2 {
            let rest = segs[1..].join("/");
            for size in MOSAIC_SIZES {
                out.push(format!("https://{host}/{size}/{rest}"));
            }
        } else if let [.., "image", id] = segs.as_slice() {
            if id.len() == 40 && id.chars().all(|c| c.is_ascii_hexdigit()) {
                let (family, hash) = (&id[..8], &id[16..]);
                for code in SIZE_CODES {
                    out.push(format!("https://{host}/image/{family}{code}{hash}"));
                }
            }
        }
        out.push(raw.clone());
    }
    let mut seen = HashSet::new();
    out.retain(|u| seen.insert(u.clone()));
    out
}

async fn fetch_image(http: &reqwest::Client, url: &str) -> Option<Cover> {
    let resp = http.get(url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let bytes = resp.bytes().await.ok()?.to_vec();
    let size = imagesize::blob_size(&bytes).ok()?;
    Some(Cover { width: size.width as u32, height: size.height as u32, bytes })
}

pub async fn best_cover(http: &reqwest::Client, api_urls: &[String]) -> AppResult<Cover> {
    let urls = candidates(api_urls);
    if urls.is_empty() {
        return Err(AppError::new("NO_COVER", "playlist has no cover"));
    }
    let results = join_all(urls.iter().map(|u| fetch_image(http, u))).await;
    results
        .into_iter()
        .flatten()
        .max_by_key(|c| (c.width as u64 * c.height as u64, c.bytes.len()))
        .ok_or_else(|| AppError::new("NO_COVER", "could not download any cover variant"))
}

// ---------- filenames ----------

/// Makes a string safe as a file name on Windows and macOS.
pub fn sanitize(s: &str) -> String {
    let mut out: String = s
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| match c {
            '/' | '\\' | '|' => '-',
            ':' => '-',
            '"' => '\'',
            '<' | '>' | '*' | '?' => '_',
            c => c,
        })
        .collect();
    out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = out.trim_matches(|c: char| c == '.' || c == ' ').to_owned();
    // Keep names comfortably below path limits.
    let limited: String = trimmed.chars().take(120).collect();
    limited.trim_end_matches(|c: char| c == '.' || c == ' ').to_owned()
}

pub fn base_name(user: &str, playlist: &str) -> String {
    let user = sanitize(user);
    let name = sanitize(playlist);
    let user = if user.is_empty() { "Spotify".to_owned() } else { user };
    let name = if name.is_empty() { "Untitled".to_owned() } else { name };
    format!("{user} - {name}")
}

/// Appends " (2)", " (3)"… when two playlists in the same batch share a name.
pub fn unique_path(dir: &Path, base: &str, taken: &mut HashSet<String>) -> PathBuf {
    let mut n = 1;
    loop {
        let name = if n == 1 { format!("{base}.jpeg") } else { format!("{base} ({n}).jpeg") };
        if taken.insert(name.to_lowercase()) {
            return dir.join(name);
        }
        n += 1;
    }
}

// ---------- download job ----------

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: String,
    pub name: String,
    pub user: String,
    pub images: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub id: String,
    pub status: &'static str,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub file: Option<String>,
    pub error: Option<String>,
}

pub async fn download_one(http: &reqwest::Client, job: &Job, path: &Path) -> AppResult<(u32, u32)> {
    let cover = best_cover(http, &job.images).await?;
    tokio::fs::write(path, &cover.bytes).await?;
    Ok((cover.width, cover.height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes() {
        assert_eq!(sanitize("a/b:c?*"), "a-b-c__");
        assert_eq!(sanitize("  hi   there.. "), "hi there");
        assert_eq!(base_name("Davi", "Rock / Metal"), "Davi - Rock - Metal");
        assert_eq!(base_name("", ""), "Spotify - Untitled");
    }

    #[test]
    fn dedupes() {
        let mut t = HashSet::new();
        let d = Path::new("x");
        assert_eq!(unique_path(d, "A - B", &mut t), d.join("A - B.jpeg"));
        assert_eq!(unique_path(d, "a - b", &mut t), d.join("a - b (2).jpeg"));
    }

    /// Hits the real CDN: `cargo test -- --ignored`
    #[tokio::test]
    #[ignore]
    async fn upgrades_live() {
        let http = reqwest::Client::new();
        let c = best_cover(&http, &["https://i.scdn.co/image/ab67706f00000002ae9e9a623f64b07a8e706e68".into()])
            .await
            .unwrap();
        assert!(c.width >= 1280, "got {}x{}", c.width, c.height);
    }

    #[test]
    fn builds_candidates() {
        let c = candidates(&["https://i.scdn.co/image/ab67706f00000002ae9e9a623f64b07a8e706e68".into()]);
        assert!(c.contains(&"https://i.scdn.co/image/ab67706f00000004ae9e9a623f64b07a8e706e68".to_string()));
        let m = candidates(&["https://mosaic.scdn.co/640/aaa".into()]);
        assert_eq!(m[0], "https://mosaic.scdn.co/1280/aaa");
    }
}
