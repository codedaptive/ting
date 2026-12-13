//! `swift_argument_labels`: a Swift call's argument labels.

use std::sync::OnceLock;

use regex::Regex;

use crate::split_top_level::split_top_level;

/// A Swift call's argument labels from its argument list, `_` for an unlabelled argument (fork `swiftArgumentLabels`):
/// `(on: db, 3)` gives `on`, `_`. A `::` after the name is no label.
pub(crate) fn swift_argument_labels(args: &str) -> Vec<String> {
    static LABEL: OnceLock<Regex> = OnceLock::new();
    let label = LABEL.get_or_init(|| {
        Regex::new(r"^\s*([A-Za-z_]\w*)\s*:(:)?").expect("the label pattern is a valid regex")
    });
    if args.trim().is_empty() {
        return Vec::new();
    }
    split_top_level(args)
        .iter()
        .map(|a| match label.captures(a) {
            Some(c) if c.get(2).is_none() => c[1].to_string(),
            _ => "_".to_string(),
        })
        .collect()
}
