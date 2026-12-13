//! `read_rust_bindings`: the names a read Rust file binds.

use std::collections::HashMap;

use crate::bind_closures::bind_closures;
use crate::bind_fors::bind_fors;
use crate::bind_lets::bind_lets;
use crate::bind_matches::bind_matches;
use resolve_rust_blocks::RustBinding;
use resolve_rust_blocks::RustScopes;

/// Every name the file `read_rust_scopes` read binds (the fork's `readRustBindings`), each with its bindings in the
/// order the passes find them: function and closure parameters, `let`s and `if let` / `while let` conditions, `for`
/// patterns, `match` arms. A name a pattern may bind is bound, typed or not, so that it hides the declarations around
/// it rather than taking their type.
pub(crate) fn read_rust_bindings(s: &RustScopes) -> HashMap<String, Vec<RustBinding>> {
    let mut out = HashMap::new();
    bind_closures(s, &mut out);
    bind_lets(s, &mut out);
    bind_fors(s, &mut out);
    bind_matches(s, &mut out);
    out
}
