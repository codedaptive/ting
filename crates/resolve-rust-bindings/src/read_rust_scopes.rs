//! `read_rust_scopes`: read a Rust file for its blocks, functions and `impl`s.

use std::sync::OnceLock;

use ::strip_comments_rust::blank_rust_code;

use crate::brace_events::brace_events;
use resolve_rust_tokens::pair_brackets;
use crate::read_fns::read_fns;
use resolve_rust_blocks::read_impls;
use resolve_scope_data::RustScopes;

/// A Rust file read for its bindings (the fork's `readRustScopes`): its blanked text, line starts, paired brackets,
/// functions with bodies, `impl` and `trait` blocks and brace events. A reader, not a parser: each form is read from
/// its keyword. The bindings themselves are read on the first lookup.
pub fn read_rust_scopes(source: &str) -> RustScopes {
    let code = blank_rust_code(source);
    let mut line_starts = vec![0];
    line_starts.extend(code.match_indices('\n').map(|(i, _)| i + 1));
    let close = pair_brackets(&code);
    let fns = read_fns(&code, &close);
    let impls = read_impls(&code, &close);
    let (events, open_after) = brace_events(code.as_bytes());
    RustScopes {
        code,
        line_starts,
        fns,
        impls,
        close,
        events,
        open_after,
        bindings: OnceLock::new(),
    }
}
