//! `match_http`: the one route a request's method and segments reach (fork 4fdda779, tier-synthesizer.ts:411-461).

use std::sync::OnceLock;

use regex::Regex;

use crate::http_routes::HttpRoute;

/// The best-scoring route that takes `method` and matches `segs`; `None` when none matches or two tie (4fdda779
/// :438-461). The fork's suffix branch (:447-452, a client path that began with a base URL) is not ported: the test
/// request pass always matches whole paths (`suffix: false`, :1195).
pub(crate) fn match_http<'r>(
    method: &str,
    segs: &[String],
    routes: &'r [HttpRoute],
) -> Option<&'r HttpRoute> {
    let mut best = None;
    let mut best_score = 0;
    let mut tied = false;
    for route in routes {
        if route.method != "ALL" && route.method != "ANY" && route.method != method {
            continue;
        }
        let Some(score) = score_path(segs, &route.segs) else {
            continue;
        };
        if best.is_none() || score > best_score {
            best = Some(route);
            best_score = score;
            tied = false;
        } else if score == best_score {
            tied = true;
        }
    }
    if tied {
        None
    } else {
        best
    }
}

/// How well the client's segments match a route's: 3 a literal, 2 a parameter, one per segment a catch-all takes;
/// `None` when they do not match. A hole (`*`) fills a parameter, never a literal (4fdda779 :414-436).
fn score_path(client: &[String], route: &[String]) -> Option<usize> {
    let mut score = 0;
    let mut i = 0;
    for seg in route {
        if catch_all().is_match(seg) {
            if i >= client.len() {
                return None;
            }
            score += client.len() - i;
            i = client.len();
            continue;
        }
        let c = client.get(i)?;
        if seg.starts_with([':', '{', '[', '<', '*']) || seg.ends_with('?') {
            score += 2;
        } else if c == seg {
            score += 3;
        } else {
            return None;
        }
        i += 1;
    }
    (i == client.len()).then_some(score)
}

/// A segment that takes the rest of the path: `*`, `[...x]`, `{*x}`, `:x*`, `{x:*}` (4fdda779 :412; `\w` is ASCII).
fn catch_all() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"^(?:\*|\[\.\.\.|\{\*|:[0-9A-Za-z_$]+\*$|\{[0-9A-Za-z_$]+:\*\}|\*[0-9A-Za-z_$]*$)",
        )
        .expect("literal regex")
    })
}
