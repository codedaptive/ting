//! `vb_base_type_names_around`: the names of the types around a line and of what they inherit.

use std::collections::HashSet;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use crate::vb_supertypes_of::vb_supertypes_of;
use resolve_vbnet_source::{VB_TYPE_KINDS, vb_project_types_named, vb_types_around};

/// How many levels of inheritance the walk follows.
const DEPTH: usize = 5;

/// The lowercased names of the types around `file:line` and of the classes they inherit, walked by name up to five
/// levels (each inherited name, not an `Implements` one, taken to every project type of that name): the types whose
/// nested types code there names bare, as `Dim ret As New MenuList` in a `VideoEncoder` subclass (fork
/// `baseTypeNamesAround`, vbnet-receivers.ts:757-784).
pub(crate) fn vb_base_type_names_around(file: &str, line: u32, ctx: &dyn ResolutionContext) -> HashSet<String> {
    let mut names = HashSet::new();
    let mut frontier = vb_types_around(file, line, ctx);
    for _ in 0..DEPTH {
        if frontier.is_empty() {
            break;
        }
        let mut next: Vec<Node> = Vec::new();
        for t in &frontier {
            if !names.insert(t.name.to_lowercase()) {
                continue;
            }
            for sup in vb_supertypes_of(t, ctx).iter().filter(|s| !s.implemented) {
                next.extend(vb_project_types_named(&sup.name, ctx, &VB_TYPE_KINDS));
            }
        }
        frontier = next;
    }
    names
}
