//! `LocalHttpUrl::parse`: the botLink HTTP address guard.

use super::local_http_url::LocalHttpUrl;

impl LocalHttpUrl {
    /// The URL `raw` names, or None when it names anything but the Ting server on this machine, so the
    /// caller exits 64 before anything connects. Accepted: scheme `http` (in any case), host `127.0.0.1` or
    /// `localhost`, an optional port (80 when absent or empty), and a path (`/mcp`, the server's one endpoint,
    /// when absent). Refused: every other scheme (`https` included: the server speaks plain HTTP on loopback),
    /// every other host, `[::1]` and `0.0.0.0` included (the server binds 127.0.0.1 only), a user part
    /// (`user@`), port 0, and any control character or space, NUL included, which could not travel in the
    /// request line.
    pub fn parse(raw: &str) -> Option<LocalHttpUrl> {
        if raw.chars().any(|c| c.is_control() || c == ' ') {
            return None;
        }
        if !raw.get(..7)?.eq_ignore_ascii_case("http://") {
            return None;
        }
        let rest = &raw[7..];
        let (authority, path) = match rest.find('/') {
            Some(at) => (&rest[..at], &rest[at..]),
            None => (rest, "/mcp"),
        };
        let (host, port) = match authority.split_once(':') {
            Some((host, "")) => (host, 80),
            Some((host, port)) if port.bytes().all(|b| b.is_ascii_digit()) => (host, port.parse().ok()?),
            Some(_) => return None,
            None => (authority, 80),
        };
        let host = host.to_ascii_lowercase();
        if port == 0 || (host != "127.0.0.1" && host != "localhost") {
            return None;
        }
        Some(LocalHttpUrl {
            host,
            port,
            path: path.to_string(),
        })
    }
}
