//! Turns whatever the user pasted (profile link, URI, raw ID…) into an ID.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpotifyRef {
    User(String),
    Playlist(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    User,
    Playlist,
}

fn decode(s: &str) -> String {
    percent_encoding::percent_decode_str(s).decode_utf8_lossy().into_owned()
}

/// `default` decides what a bare ID means, since a bare ID can't tell us by itself.
pub fn parse(input: &str, default: Kind) -> Option<SpotifyRef> {
    let s = input.trim().trim_matches(|c| c == '<' || c == '>' || c == '"' || c == '\'').trim();
    if s.is_empty() {
        return None;
    }

    // spotify:user:ID / spotify:playlist:ID / spotify:user:ID:playlist:ID
    if let Some(rest) = s.strip_prefix("spotify:") {
        return from_segments(rest.split(':').map(decode).collect());
    }

    // Links, with or without scheme.
    let looks_like_url = s.starts_with("http://") || s.starts_with("https://") || s.contains("spotify.com/");
    if looks_like_url {
        let with_scheme = if s.contains("://") { s.to_owned() } else { format!("https://{s}") };
        let url = url::Url::parse(&with_scheme).ok()?;
        let host = url.host_str()?.to_ascii_lowercase();
        if !(host == "spotify.com" || host.ends_with(".spotify.com")) {
            return None;
        }
        let segs: Vec<String> = url.path_segments()?.filter(|p| !p.is_empty()).map(decode).collect();
        return from_segments(segs);
    }

    // Bare ID (allow a leading @ out of habit).
    let id = s.trim_start_matches('@');
    let valid = !id.is_empty() && id.chars().all(|c| c.is_alphanumeric() || "._-+".contains(c));
    if !valid {
        return None;
    }
    Some(match default {
        Kind::User => SpotifyRef::User(id.to_owned()),
        Kind::Playlist => SpotifyRef::Playlist(id.to_owned()),
    })
}

fn from_segments(segs: Vec<String>) -> Option<SpotifyRef> {
    // Drop locale/embed prefixes like /intl-pt/ or /embed/.
    let segs: Vec<&str> = segs
        .iter()
        .map(String::as_str)
        .filter(|s| !s.starts_with("intl-") && *s != "embed")
        .collect();
    let after = |key: &str| segs.iter().position(|s| *s == key).and_then(|i| segs.get(i + 1)).map(|s| s.to_string());
    if let Some(id) = after("playlist").filter(|s| !s.is_empty()) {
        return Some(SpotifyRef::Playlist(id));
    }
    after("user").filter(|s| !s.is_empty()).map(SpotifyRef::User)
}

/// Whether the link is a spotify.link short link that needs a redirect lookup.
pub fn is_short_link(input: &str) -> bool {
    let s = input.trim();
    s.contains("spotify.link/") || s.contains("spotify.app.link/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use SpotifyRef::*;

    #[test]
    fn parses_everything() {
        let u = |s: &str| parse(s, Kind::User);
        assert_eq!(u("https://open.spotify.com/user/abc123?si=xyz"), Some(User("abc123".into())));
        assert_eq!(u("open.spotify.com/intl-pt/user/abc123"), Some(User("abc123".into())));
        assert_eq!(u("spotify:user:abc123"), Some(User("abc123".into())));
        assert_eq!(u("abc123"), Some(User("abc123".into())));
        assert_eq!(u("@john.doe"), Some(User("john.doe".into())));
        assert_eq!(u("https://open.spotify.com/user/a%2Bb"), Some(User("a+b".into())));
        assert_eq!(
            u("https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M?si=1"),
            Some(Playlist("37i9dQZF1DXcBWIGoYBM5M".into()))
        );
        assert_eq!(
            parse("37i9dQZF1DXcBWIGoYBM5M", Kind::Playlist),
            Some(Playlist("37i9dQZF1DXcBWIGoYBM5M".into()))
        );
        assert_eq!(u("spotify:user:me:playlist:XYZ"), Some(Playlist("XYZ".into())));
        assert_eq!(u("https://example.com/user/abc"), None);
        assert_eq!(u("hello world"), None);
    }
}
