//! `rust_globbed_items`: the items of a name that globs bring in.

use std::collections::HashSet;

use resolve_rust_roots::RustModule;
use crate::rust_module_items::rust_module_items;
use resolve_rust_modules::rust_module_within;
use resolve_rust_modules::rust_walk_modules;
use resolve_rust_roots::Walked;
use resolve_scope_data::RustUsePath;
use resolve_rust_context::RustCx;
use shared_model::Node;

/// The items named `name` that `globs` bring in, each walked from the module `from_of` gives for it (the fork's
/// `rustGlobbedItems`): what the module a glob names lets the importer see, all of it from inside (`use super::*`),
/// its public part from anywhere else. A glob that brings the name in settles it (two globs bringing in two items of
/// one name don't compile), so one the walk cannot follow (dioxus's `elements::prelude::*`, a macro's module) matters
/// only when none does: then the answer is `None`.
pub(crate) fn rust_globbed_items(
    globs: &[RustUsePath],
    from_of: &dyn Fn(&RustUsePath) -> RustModule,
    name: &str,
    cx: RustCx,
    seen: &mut HashSet<String>,
) -> Option<Vec<Node>> {
    let mut found = Vec::new();
    let mut unknown = false;
    for g in globs {
        let from = from_of(g);
        let items = match rust_walk_modules(&g.segs, &from, cx, 0) {
            Some(Walked::Outside) => continue,
            Some(Walked::Module(module)) => {
                let outside = !rust_module_within(&from, &module, cx);
                rust_module_items(&module, name, cx, seen, outside)
            }
            None => None,
        };
        match items {
            Some(items) => found.extend(items),
            None => unknown = true,
        }
    }
    (!found.is_empty() || !unknown).then_some(found)
}
