//! Done 6 (a), third part: building the overlay leaves the base index untouched.
use std::collections::BTreeMap;

use crate::done::Assertion;

use super::{restamped_paths, BUILD_OVERLAY_SITE};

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
        site: BUILD_OVERLAY_SITE.into(),
    }
}
