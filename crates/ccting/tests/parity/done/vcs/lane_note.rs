//! The note a Done 9 failure line carries when its owner comes from the zone guard and not rules/product.md.
use super::owning_lane;

/// Crates rules/product.md gives no lane.
const UNLISTED: [&str; 3] = ["vcs", "fts-tokens", "name-segments"];

/// Crates rules/product.md lists with the orchestrator.
const ORCHESTRATOR_LISTED: [&str; 3] = ["shared", "kernel", "cli"];

/// For repo-relative `path` in a crate whose lane the zone guard decides and rules/product.md does not, the note
/// naming that, with the guard's lane (owning_lane): `product.md lists no lane for crates/<c>; ...` or
/// `product.md lists crates/<c> with the orchestrator; ...`, each ending `the zone guard places it with <lane>`.
/// `None` for any other path.
pub fn lane_note(path: &str) -> Option<String> {
    let krate = path.strip_prefix("crates/")?.split('/').next()?;
    let listing = if UNLISTED.contains(&krate) {
        format!("product.md lists no lane for crates/{krate}")
    } else if ORCHESTRATOR_LISTED.contains(&krate) {
        format!("product.md lists crates/{krate} with the orchestrator")
    } else {
        return None;
    };
    Some(format!("{listing}; the zone guard places it with {}", owning_lane(path)))
}
