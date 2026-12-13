//! The single route a list of href segments denotes (fork frameworks/expo-router.ts:681-735).

use crate::route_table::RouteTable;
use ::shared_model::Node;

/// The route serving `/` + `segs` exactly; otherwise the best-scoring parameterized route. Per slot a literal match
/// scores 3, a parameter 2 and a hole (`*`) against a literal 1; a catch-all takes one or more segments, scoring one
/// per segment. Two routes tied for the best score are ambiguous: `None`, as is no match.
pub(crate) fn match_route<'t>(segs: &[String], table: &'t RouteTable) -> Option<&'t Node> {
    if let Some(exact) = table.exact.get(&format!("/{}", segs.join("/"))) {
        return Some(exact);
    }
    let mut best: Option<(&Node, usize)> = None;
    let mut tied = false;
    for entry in &table.dynamic {
        let Some(score) = score_match(segs, &entry.segs) else {
            continue;
        };
        match best {
            Some((_, best_score)) if score == best_score => tied = true,
            Some((_, best_score)) if score < best_score => {}
            _ => {
                best = Some((&entry.node, score));
                tied = false;
            }
        }
    }
    best.filter(|_| !tied).map(|(node, _)| node)
}

/// A route segment that takes one value: Expo's `[id]`, or `:id` (expo-router.ts:704-707).
fn is_param_segment(seg: &str) -> bool {
    (seg.starts_with('[') && seg.ends_with(']')) || (seg.starts_with(':') && !seg.ends_with('*'))
}

/// A route segment that takes the rest of the path: `[...slug]`, or `:slug*` (expo-router.ts:709-712).
fn is_catch_all_segment(seg: &str) -> bool {
    (seg.starts_with("[...") && seg.ends_with(']')) || (seg.starts_with(':') && seg.ends_with('*'))
}

/// How well `href` fits the route's segments, or `None` when it does not (expo-router.ts:714-735).
fn score_match(href: &[String], route: &[String]) -> Option<usize> {
    let mut score = 0;
    let mut i = 0;
    for seg in route {
        if is_catch_all_segment(seg) {
            if i >= href.len() {
                return None;
            }
            score += href.len() - i;
            i = href.len();
            continue;
        }
        let h = href.get(i)?;
        score += if is_param_segment(seg) {
            2
        } else if h == seg {
            3
        } else if h == "*" {
            1
        } else {
            return None;
        };
        i += 1;
    }
    (i == href.len()).then_some(score)
}
