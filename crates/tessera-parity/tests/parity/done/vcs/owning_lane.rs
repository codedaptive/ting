//! The lane that owns a source path: the lane that can change the code there.

/// Each lane's crates, following the zone guard: rules/product.md's lanes, plus the crates the guard places that
/// product.md does not (`vcs` with sync, `shared`, `fts-tokens` and `name-segments` with store, `kernel` with extract
/// and `cli` with server); lane_note names them on a failure line.
const LANE_CRATES: [(&str, &[&str]); 6] = [
    ("store", &["store", "shared", "fts-tokens", "name-segments"]),
    (
        "extract",
        &[
            "source-files", "extract-base", "extract-preparse", "extract-erlang", "extract-terraform", "extract-nix",
            "extract-solidity", "extract-pascal", "extract-objc", "extract-arkts", "extract-cfml", "extract", "kernel",
        ],
    ),
    ("resolve", &["strip-comments", "resolve-base", "resolve"]),
    ("sync", &["repo-state", "watcher", "index", "watch-sync", "builder", "builder-process", "vcs"]),
    (
        "tools",
        &[
            "search", "graph", "tool-support", "tool-explore", "tool-grep", "tool-node", "tool-nav", "tool-status",
            "tool-blast", "tool-orphans", "tool-suspects", "tool-symbol", "tool-parse-check", "tool-changed",
        ],
    ),
    (
        "server",
        &["host-lock", "server-core", "server-host", "cli-support", "cli-index", "cli-nav", "cli-host", "cli-botlink", "cli"],
    ),
];

/// The lanes with a folder of their own under `crates/tessera/tests/`; `cli` is the server lane's.
const TEST_FOLDER_LANES: [&str; 6] = ["server", "cli", "resolve", "sync", "tools", "parity"];

/// The lanes with a folder of their own under `crates/tessera/tests/validation/`.
const VALIDATION_FOLDER_LANES: [&str; 6] = ["extract", "resolve", "server", "store", "sync", "tools"];

/// The lane whose walls hold repo-relative `path`. The crate is the segment after `crates/`. Under crates/tessera,
/// `tests/<lane>/` and `tests/validation/<lane>/` give that lane (`tests/cli/` the server lane) and anything else
/// the server lane. A crate no lane lists, or a path outside `crates/`, gives `orchestrator`.
pub fn owning_lane(path: &str) -> String {
    let Some(rest) = path.strip_prefix("crates/") else {
        return "orchestrator".to_string();
    };
    let mut segments = rest.split('/');
    let krate = segments.next().unwrap_or_default();
    if krate == "tessera-parity" {
        return "parity".to_string();
    }
    if krate == "tessera" {
        return tessera_lane(segments.collect::<Vec<_>>().as_slice()).to_string();
    }
    LANE_CRATES
        .iter()
        .find(|(_, crates)| crates.contains(&krate))
        .map_or("orchestrator", |(lane, _)| lane)
        .to_string()
}

/// The lane of a path inside crates/tessera, given its segments after `crates/tessera/`.
fn tessera_lane(segments: &[&str]) -> &'static str {
    let lane = match segments {
        ["tests", "validation", lane, _, ..] => VALIDATION_FOLDER_LANES.iter().find(|l| *l == lane),
        ["tests", lane, _, ..] => TEST_FOLDER_LANES.iter().find(|l| *l == lane),
        _ => None,
    };
    match lane {
        Some(&"cli") | None => "server",
        Some(lane) => *lane,
    }
}
