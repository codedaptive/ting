//! Indexed Objective-C methods grouped by their candidate Swift base names.

use std::collections::BTreeMap;

use super::{
    swift_base_names_for_objc_selector::swift_base_names_for_objc_selector, SwiftObjcFramework,
};
use ::resolve_base::context::ResolutionContext;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

// Common Cocoa names are too generic to pick a project-local implementation reliably; leave them to ordinary matching.
const GENERIC_NAMES: &[&str] = &[
    "init",
    "description",
    "debugDescription",
    "hash",
    "isEqual",
    "isEqualTo",
    "copy",
    "mutableCopy",
    "class",
    "self",
    "count",
    "length",
    "value",
    "name",
    "data",
    "string",
    "object",
    "add",
    "remove",
    "update",
    "load",
    "save",
    "reload",
    "cancel",
    "start",
    "stop",
    "pause",
    "resume",
    "close",
    "open",
    "show",
    "hide",
    "toString",
    "dealloc",
    "release",
    "retain",
    "autorelease",
];

pub(super) fn objc_candidates(
    name: &str,
    ctx: &dyn ResolutionContext,
    framework: &SwiftObjcFramework,
) -> Vec<Node> {
    let mut methods = ctx.get_nodes_by_language_and_kind(Language::Objc, NodeKind::Method);
    methods.sort_by(|a, b| {
        a.file_path
            .cmp(&b.file_path)
            .then(a.start_line.cmp(&b.start_line))
    });
    let mut cache = framework
        .objc_cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if cache.0 != methods {
        let map = build_objc_map(&methods);
        *cache = (methods, map);
    }
    cache.1.get(name).cloned().unwrap_or_default()
}

fn build_objc_map(methods: &[Node]) -> BTreeMap<String, Vec<Node>> {
    let mut map: BTreeMap<String, Vec<Node>> = BTreeMap::new();
    for node in methods {
        for base in swift_base_names_for_objc_selector(&node.name) {
            if (base == node.name && !node.name.contains(':'))
                || GENERIC_NAMES.contains(&base.as_str())
            {
                continue;
            }
            map.entry(base).or_default().push(node.clone());
        }
    }
    map
}
