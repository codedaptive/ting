//! `rust_uses_of`: read what a Rust file's `use`s bind, and its inline modules.

use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock};

use ::strip_comments_rust::blank_rust_code;

use resolve_rust_uses::is_pub_use;
use resolve_rust_uses::path_mods;
use resolve_rust_uses::plain_mods;
use resolve_rust_uses::record_use;
use resolve_rust_uses::rust_code_braces;
use resolve_rust_uses::rust_mod_blocks;
use resolve_rust_uses::rust_starts_binary;
use resolve_rust_uses::rust_use_scopes;
use resolve_scope_data::RustUses;
use resolve_rust_uses::use_statements;
use crate::rust_dependency_crates::rust_dependency_crates;
use crate::rust_cx::RustCx;

/// Whether the `use` at `kw` may be in a block: indented, or after a brace on its line.
fn may_be_nested(text: &str, kw: usize) -> bool {
    let start = text[..kw].rfind('\n').map_or(0, |i| i + 1);
    let before = &text.as_bytes()[start..kw];
    before.first().is_some_and(|c| c.is_ascii_whitespace()) || before.iter().any(|&c| c == b'{' || c == b'}')
}

/// A Rust file's `use`s and layout (the fork's `rustUsesOf`), read once per memo: comments and strings blanked first (a
/// doc comment's "…use the Option…", a string's `"use crate::x;"` is no `use`); the braces are read for inline modules,
/// and for the block a `use` is in when one may be in a block. Braces that don't pair say nothing: every `use` then
/// counts for its module.
pub fn rust_uses_of(file_path: &str, cx: RustCx) -> Arc<RustUses> {
    if let Some(hit) = cx.memo.uses.get(file_path) {
        return hit;
    }
    let text = blank_rust_code(&cx.ctx.read_file(file_path).unwrap_or_default());
    let dependencies = rust_dependency_crates(cx);
    let statements = use_statements(&text);
    let kws: Vec<usize> = statements.iter().map(|&(_, kw, _)| kw).collect();
    let braces: OnceLock<Vec<usize>> = OnceLock::new();
    let code_braces = || braces.get_or_init(|| rust_code_braces(&text)).clone();
    let (blocks, balanced) = rust_mod_blocks(&text, &code_braces);
    let mut uses = RustUses { blocks, balanced, ..RustUses::default() };
    let scopes = if kws.iter().any(|&kw| may_be_nested(&text, kw)) {
        let mod_opens: BTreeSet<usize> = uses.blocks.iter().map(|b| b.open).collect();
        rust_use_scopes(&text, &kws, &code_braces(), &mod_opens)
    } else {
        None
    };
    for (i, &(at, kw, tree)) in statements.iter().enumerate() {
        let scope = scopes.as_ref().and_then(|s| s[i]);
        record_use(&mut uses, tree, at, is_pub_use(&text, kw), scope, &dependencies);
    }
    uses.path_mods = path_mods(&text);
    uses.plain_mods = plain_mods(&text);
    uses.main = rust_starts_binary(&text);
    uses.line_starts = std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect();
    cx.memo.uses.put(file_path.to_string(), Arc::new(uses))
}
