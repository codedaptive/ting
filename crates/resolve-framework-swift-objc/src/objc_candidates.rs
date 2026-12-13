//! Indexed Objective-C methods grouped by their candidate Swift base names.

use std::collections::BTreeMap;

use crate::swift_base_names_for_objc_selector::swift_base_names_for_objc_selector;
use crate::swift_objc_framework::SwiftObjcFramework;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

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

pub(crate) fn objc_candidates(
    name: &str,
    ctx: &dyn ResolutionContext,
    framework: &SwiftObjcFramework,
) -> Vec<Node> {
    // The cache holds one ordered method snapshot and its map. ResolutionContext has no stable identity,
    // so enumerate methods on every lookup and rebuild the map when the snapshot differs, as when the context changes.
    // The fork keeps one WeakMap entry per context and builds it once (swift-objc.ts:42-53, 116-141).
    // Answers are the same.
    let mut methods: Vec<Node> = ctx
        .get_all_files()
        .into_iter()
        .flat_map(|file| ctx.get_nodes_in_file(&file))
        .filter(|node| node.language == Language::Objc && node.kind == NodeKind::Method)
        .collect();
    // Stable sorting retains index query order when both source coordinates tie.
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
        // Build before replacing so the cache always holds a complete snapshot/map pair.
        *cache = (methods.clone(), build_objc_map(&methods));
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
