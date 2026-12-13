//! Done 6 (a), third part: building the overlay leaves the base index untouched.
use std::collections::BTreeMap;

use crate::done::Assertion;

use super::restamped_paths;

/// Assertion "6a3": the overlay build writes only to the overlay (server spec rule 11: "The sync reads through the
/// base and writes only to the overlay"). `init` and `before` are the base db's file stamps (path -> (indexed_at,
/// content_hash)) right after the base's init and just before the landing. PASS when `init` holds rows and no path
/// is restamped between the two (restamped_paths). It compares the base's files rows only, not its nodes or edges.
pub fn judge_base_untouched(
    init: &BTreeMap<String, (String, String)>,
    before: &BTreeMap<String, (String, String)>,
) -> Assertion {
    let restamped = restamped_paths(init, before);
    let evidence = if init.is_empty() {
        "no base file rows read after init".to_string()
    } else {
        format!("{} base file rows after init; restamped since: {:?}", init.len(), restamped.iter().collect::<Vec<_>>())
    };
    Assertion {
        id: "6a3".into(),
        pass: !init.is_empty() && restamped.is_empty(),
        evidence,
        owner: "sync".into(),
        site: "crates/index/src/overlay/build_overlay.rs:35".into(),
    }
}
