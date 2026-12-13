use super::{BotHttp, LocalHttpUrl, PathBuf, local_socket_address};

/// The raw `--socket` value and the raw `--http` choice among `tokens` (`Some(None)`: `--http` with no URL),
/// and the tokens without them. They are taken wherever they appear, even among a call's `--key value` pairs,
/// where they would otherwise pass as tool arguments.
#[allow(clippy::type_complexity)]
pub(super) fn take_address(
    tokens: &[String],
) -> Result<(Option<String>, Option<Option<String>>, Vec<String>), String> {
    let mut socket = None;
    let mut http = None;
    let mut rest = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if let Some((value, used)) = http_at(tokens, i) {
            if http.replace(value).is_some() {
                return Err("'--http' was given twice".to_string());
            }
            i += used;
        } else if let Some((value, used)) = socket_at(tokens, i)? {
            if socket.replace(value).is_some() {
                return Err("'--socket' was given twice".to_string());
            }
            i += used;
        } else {
            rest.push(tokens[i].clone());
            i += 1;
        }
    }
    if socket.is_some() && http.is_some() {
        return Err(
            "'--socket' and '--http' name two ways to the server: give at most one of them".to_string(),
        );
    }
    Ok((socket, http, rest))
}

/// The `--http` choice `tokens[i]` starts and how many tokens it takes, or None when it is not `--http`.
/// After a bare `--http`, the next token is its URL only when it starts with `http://` or `https://` (in any
/// ASCII case), so `rpc --http '<frame>'` and `call <tool> --http '<arguments>'` leave the frame or arguments
/// to the operation even when they contain `://`; an `https` URL taken here is refused by `checked_address`.
fn http_at(tokens: &[String], i: usize) -> Option<(Option<String>, usize)> {
    if let Some(url) = tokens[i].strip_prefix("--http=") {
        return Some((Some(url.to_string()), 1));
    }
    if tokens[i] != "--http" {
        return None;
    }
    let url = tokens.get(i + 1).filter(|next| is_http_url(next)).cloned();
    let used = 1 + usize::from(url.is_some());
    Some((url, used))
}

/// Whether `token` starts with `http://` or `https://`, in any ASCII case.
fn is_http_url(token: &str) -> bool {
    ["http://", "https://"].iter().any(|scheme| {
        token
            .get(..scheme.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(scheme))
    })
}

/// The `--socket` value `tokens[i]` starts and how many tokens it takes, None when it is not `--socket`, or
/// the usage error for a `--socket` with no value.
fn socket_at(tokens: &[String], i: usize) -> Result<Option<(String, usize)>, String> {
    if let Some(path) = tokens[i].strip_prefix("--socket=") {
        return Ok(Some((path.to_string(), 1)));
    }
    if tokens[i] != "--socket" {
        return Ok(None);
    }
    let path = tokens.get(i + 1).ok_or("'--socket' needs a value")?;
    Ok(Some((path.clone(), 2)))
}

/// The checked `--socket` path and `--http` choice: a value naming anything but the Ting server on this
/// machine is the usage error.
pub(super) fn checked_address(
    socket: Option<String>,
    http: Option<Option<String>>,
) -> Result<(Option<PathBuf>, Option<BotHttp>), String> {
    let socket = match socket {
        None => None,
        Some(raw) => Some(local_socket_address(&raw).ok_or_else(|| {
            format!(
                "'--socket' must be the path of a local Unix socket (an absolute path, or unix:<absolute \
                 path>): botlink talks only to the Ting server on this machine; got '{raw}'"
            )
        })?),
    };
    let http = match http {
        None => None,
        Some(None) => Some(BotHttp::Recorded),
        Some(Some(raw)) => Some(LocalHttpUrl::parse(&raw).map(BotHttp::Url).ok_or_else(|| {
            format!(
                "'--http' must be a URL of the Ting server on this machine (http://127.0.0.1[:<port>][/<path>] \
                 or http://localhost[:<port>][/<path>]): botlink talks only to the Ting server on this \
                 machine; got '{raw}'"
            )
        })?),
    };
    Ok((socket, http))
}
