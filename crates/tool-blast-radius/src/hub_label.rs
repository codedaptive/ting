//! `hub_label`: the label of a module or area.

use super::short_label;

/// The fork's `hubLabel` (blast.ts:622-625): the first non-empty name of `names`, shortened; `fallback` when
/// there is none.
pub fn hub_label(names: &[String], fallback: &str) -> String {
    names
        .iter()
        .find(|n| !n.is_empty())
        .map_or_else(|| fallback.to_string(), |head| short_label(head))
}
