//! `rust_shadowing_local`: the local a bare name is, where it is written.

use crate::rust_scopes_of::rust_scopes_of;
use resolve_rust_roots::rust_node_offset;
use resolve_rust_items::RustVisibleUse;
use resolve_rust_bindings::rust_binding_at;
use resolve_rust_blocks::rust_fn_at;
use resolve_rust_blocks::rust_inner_block_at;
use resolve_scope_data::RustBinding;
use resolve_rust_context::RustCx;
use resolve_rust_context::rust_lines_of;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_cache::cached_regex::ALWAYS_COMPILES_UP_TO;
use resolve_base_text::rust_byte_column;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;
use regex::Regex;
use std::sync::LazyLock;

/// One character of the word pattern's `[\w$]` class: the regex crate's Unicode `\w` (letters, marks, digits,
/// connector punctuation, joiners) or `$`.
static WORD_OR_DOLLAR: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[\w$]$").ok());

fn is_word_or_dollar(c: Option<char>) -> bool {
    c.is_some_and(|c| {
        WORD_OR_DOLLAR
            .as_ref()
            .is_some_and(|word| word.is_match(c.encode_utf8(&mut [0; 4])))
    })
}

/// Whether `name` is written in `text` as a word: the pattern `(?:^|[^\w$])name(?:[^\w$]|$)`, read by hand. Some
/// occurrence, overlapping ones included (an empty name occurs at every character boundary), has neither a word
/// character nor `$` on either side.
fn written_as_word(name: &str, text: &str) -> bool {
    let mut from = 0;
    while let Some(found) = text[from..].find(name) {
        let at = from + found;
        let end = at + name.len();
        if !is_word_or_dollar(text[..at].chars().next_back())
            && !is_word_or_dollar(text[end..].chars().next())
        {
            return true;
        }
        let Some(next) = text[at..].chars().next() else {
            return false;
        };
        from = at + next.len_utf8();
    }
    false
}

/// Whether the name is written, as a word, between the caller's first line and the reference: a local is written
/// before the reference, in the function. A line is read by hand (`written_as_word`), and no pattern is built for a
/// name up to `ALWAYS_COMPILES_UP_TO` bytes; a longer one's word pattern is compiled once the name is found written, to
/// answer `false` when it does not compile.
fn written_before(name: &str, r: &UnresolvedRef, start_line: u32, cx: RustCx) -> bool {
    let Some(lines) = rust_lines_of(&r.file_path, cx) else {
        return false;
    };
    (start_line..=r.line).any(|l| {
        let text = lines
            .get((l as usize).wrapping_sub(1))
            .map_or("", |s| s.as_str());
        let text = if l == r.line {
            text.get(..rust_byte_column(text, r.column)).unwrap_or(text)
        } else {
            text
        };
        written_as_word(name, text)
    }) && (name.len() <= ALWAYS_COMPILES_UP_TO
        || cached_regex(&format!(
            r"(?:^|[^\w$]){}(?:[^\w$]|$)",
            regex::escape(name)
        ))
        .is_some())
}

/// The local the bare `name` at `offset` of `r`'s function is there (the fork's `rustShadowingLocal`): a parameter, a
/// `let`, a closure's, a pattern's, unless an item of the name is nearer: a block's own `use` in `visible`
/// (`fn f(take: fn()) { { use crate::util::take; take() } }`, and one in the body itself, a scope inside the
/// parameters') or a function the block declares. A nested `fn` sees no local of the function around it. `None` for
/// none, and for a reference from no function or method.
pub fn rust_shadowing_local(
    name: &str,
    r: &UnresolvedRef,
    offset: usize,
    visible: Option<&RustVisibleUse>,
    cx: RustCx,
) -> Option<RustBinding> {
    let caller = cx.ctx.get_node_by_id(&r.from_node_id)?;
    if !matches!(caller.kind, NodeKind::Function | NodeKind::Method)
        || !written_before(name, r, caller.start_line, cx)
    {
        return None;
    }
    let scopes = rust_scopes_of(&r.file_path, cx)?;
    let (local, _) = rust_binding_at(&scopes, name, offset)?;
    if rust_fn_at(&scopes, offset).is_some_and(|f| local.from < f.from) {
        return None;
    }
    if visible
        .and_then(|v| v.block)
        .is_some_and(|block| block >= local.from)
    {
        return None;
    }
    // `fn f(take: fn()) { fn take() {} take() }`: the block's own item.
    let own_item = cx.ctx.get_nodes_in_file(&r.file_path).iter().any(|n| {
        n.name == name && n.kind == NodeKind::Function && n.qualified_name != name && {
            let at = rust_node_offset(n, &scopes.line_starts, cx);
            rust_inner_block_at(&scopes, at)
                .is_some_and(|(open, close)| open >= local.from && open < offset && offset < close)
        }
    });
    (!own_item).then(|| local.clone())
}
