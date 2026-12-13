//! `rust_mod_blocks`: the inline modules of Rust text.

use std::collections::BTreeMap;

use crate::rust_mod_block::RustModBlock;
use resolve_rust_tokens::ident_at;
use resolve_rust_tokens::skip_space;
use resolve_rust_tokens::word_hits;

/// Each `mod name {` head of `text`: its `{` → the module's name (the fork's `/\bmod\s+(?:r#)?([A-Za-z_]\w*)\s*\{/g`).
fn heads(text: &str) -> BTreeMap<usize, String> {
    let b = text.as_bytes();
    let mut out = BTreeMap::new();
    for at in word_hits(b, "mod") {
        let mut p = skip_space(b, at + 3);
        if p == at + 3 {
            continue;
        }
        if b[p..].starts_with(b"r#") {
            p += 2;
        }
        let Some(name) = ident_at(text, p) else {
            continue;
        };
        let open = skip_space(b, p + name.len());
        if b.get(open) == Some(&b'{') {
            out.insert(open, name.to_string());
        }
    }
    out
}

/// The inline `mod name { … }` blocks of `text` (comments already blanked), in source order, read over `braces` (the
/// code braces, `rust_code_braces`), and whether every brace closes (the fork's `rustModBlocks`). A head whose `{` is in
/// a string is never among the braces. A block that never closes runs to the text's end.
pub fn rust_mod_blocks(text: &str, braces: &dyn Fn() -> Vec<usize>) -> (Vec<RustModBlock>, bool) {
    let heads = heads(text);
    let mut blocks: Vec<RustModBlock> = Vec::new();
    if heads.is_empty() {
        return (blocks, true);
    }
    let b = text.as_bytes();
    let mut open: Vec<Option<usize>> = Vec::new();
    let mut inner: Option<usize> = None;
    let mut balanced = true;
    for at in braces() {
        if b[at] == b'{' {
            let block = heads.get(&at).map(|name| {
                blocks.push(RustModBlock { name: name.clone(), open: at, close: text.len(), parent: inner });
                blocks.len() - 1
            });
            if block.is_some() {
                inner = block;
            }
            open.push(block);
            continue;
        }
        match open.pop() {
            None => balanced = false,
            Some(Some(closed)) => {
                blocks[closed].close = at;
                inner = blocks[closed].parent;
            }
            Some(None) => {}
        }
    }
    (blocks, balanced && open.is_empty())
}
