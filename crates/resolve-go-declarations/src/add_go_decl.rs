//! `add_go_decl`: record one declared Go name.

use std::collections::HashMap;

use crate::go_decl::GoDecl;

/// Appends `decl` under `name`; the blank identifier `_` declares nothing (fork `add`,
/// `src/resolution/name-matcher.ts:3444-3449`).
pub(crate) fn add_go_decl(decls: &mut HashMap<String, Vec<GoDecl>>, name: &str, decl: GoDecl) {
    if name != "_" {
        decls.entry(name.to_string()).or_default().push(decl);
    }
}
