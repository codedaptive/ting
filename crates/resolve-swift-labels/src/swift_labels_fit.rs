//! `swift_labels_fit`: do a call's argument labels fit a parameter list?

use std::sync::OnceLock;

use regex::Regex;

use crate::split_top_level::split_top_level;

/// Whether a Swift call's argument labels (`_` for none) fit a declaration's parameter list (fork `swiftLabelsFit`):
/// each parameter's external label in order, a parameter with a default value or a variadic one free to be left out.
/// A parameter's external label is its first name (`on db: Int` is `on`; `_ x: Int` is `_`), past attributes and
/// `inout`.
pub(crate) fn swift_labels_fit(labels: &[String], param_list: &str) -> bool {
    static HEAD: OnceLock<Regex> = OnceLock::new();
    let head = HEAD.get_or_init(|| {
        Regex::new(
            r"^\s*(?:@\w+(?:\([^)]*\))?\s+)*(?:inout\s+)?([A-Za-z_]\w*)(?:\s+([A-Za-z_]\w*))?\s*:",
        )
        .expect("the parameter pattern is a valid regex")
    });
    let params: Vec<(String, bool)> = if param_list.trim().is_empty() {
        Vec::new()
    } else {
        split_top_level(param_list)
            .iter()
            .map(|p| {
                let label = head
                    .captures(p)
                    .map_or("_".to_string(), |c| c[1].to_string());
                (label, p.contains('=') || p.contains("..."))
            })
            .collect()
    };
    let mut i = 0;
    for (label, optional) in &params {
        if i < labels.len() && labels[i] == *label {
            i += 1;
            continue;
        }
        if !optional {
            return false;
        }
    }
    i == labels.len()
}
