//! `add_decl`: file a declaration under its row and name.

use std::collections::HashMap;

use super::Decl;

/// Appends `decl` to the declarations filed under its (row, name), after any already there.
pub(super) fn add_decl(decls: &mut HashMap<(u32, String), Vec<Decl>>, decl: Decl) {
    decls.entry((decl.row, decl.name.clone())).or_default().push(decl);
}
