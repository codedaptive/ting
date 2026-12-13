//! `record_use`: add what one `use` statement binds to a file's `RustUses`.

use std::collections::BTreeSet;

use crate::rust_std_roots::RUST_STD_ROOTS;
use crate::rust_use_path::RustUsePath;
use crate::rust_use_scope::RustUseScope;
use crate::rust_use_tree_bindings::rust_use_tree_bindings;
use crate::rust_uses::RustUses;
use crate::use_leaves::use_leaves;
use crate::use_tree_words::use_tree_words;

/// Records the `use` statement whose match starts at `at` (the fork's per-match body of `rustUsesOf`): every path it
/// binds, the standard library's apart; then, for a path from outside the project (the standard library, a crate the
/// manifests depend on: no inline `mod support { … }` of the project's), its leaves as external names; else its leaves
/// as bound items with their path's root, its identifiers and its globbed modules. A macro's own `use $crate::…` names
/// no module of the file's.
pub fn record_use(
    uses: &mut RustUses,
    tree: &str,
    at: usize,
    is_pub: bool,
    scope: Option<RustUseScope>,
    dependencies: &BTreeSet<String>,
) {
    let (root, idents, globs) = use_tree_words(tree);
    let outside = RUST_STD_ROOTS[..3].contains(&root.as_str()) || (!root.is_empty() && dependencies.contains(&root));
    for (segs, local) in rust_use_tree_bindings(tree) {
        if segs.first().is_none_or(|s| s.starts_with('$')) {
            continue;
        }
        let std = RUST_STD_ROOTS.contains(&segs[0].as_str());
        let path = RustUsePath { segs, at, is_pub, scope };
        match (std, local) {
            (true, Some(local)) => uses.std_paths.entry(local).or_default().push(path),
            (true, None) => {}
            (false, Some(local)) => uses.paths.entry(local).or_default().push(path),
            (false, None) => uses.glob_paths.push(path),
        }
    }
    let leaves = use_leaves(tree);
    if outside {
        uses.external.extend(leaves);
        return;
    }
    for id in leaves {
        uses.bound.insert(id.clone());
        uses.bound_from.entry(id).or_default().insert(root.clone());
    }
    uses.names.extend(idents);
    uses.globs.extend(globs);
}
