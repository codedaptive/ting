//! `rust_use_scopes`: the block each `use` is written in.

use std::collections::BTreeSet;

use crate::is_rust_macro_brace::is_rust_macro_brace;
use crate::rust_use_scope::RustUseScope;

/// What an open brace is to the `use`s inside it.
enum Open {
    /// An inline module's own braces: its `use`s are the module's.
    Module,
    /// A macro's input, with every brace inside it: the scope around it.
    Macro,
    /// A block (a function's body, a block in one), by its index in `blocks`.
    Block(usize),
}

/// The block each `use` at `kws` (ascending keyword offsets) is written in (the fork's `rustUseScopes`): the innermost
/// one around it that is no module's own, read from the file's code `braces`. An inline `mod … {` is the module's, and
/// a macro's braces (`cfg_rt! {`, `macro_rules! m {`), with every brace in them, are the scope around them: tokio's
/// `cfg_sync! { pub use … }` and a `cfg_if! { if #[cfg(unix)] { pub use … } }` are the module's own `use`s. `None` for
/// a `use` of its module; the whole answer `None` when the braces don't pair.
pub fn rust_use_scopes(
    text: &str,
    kws: &[usize],
    braces: &[usize],
    mod_opens: &BTreeSet<usize>,
) -> Option<Vec<Option<RustUseScope>>> {
    let b = text.as_bytes();
    let mut blocks: Vec<RustUseScope> = Vec::new();
    let mut open: Vec<Open> = Vec::new();
    let innermost = |open: &[Open]| -> Option<usize> {
        open.iter().rev().find_map(|e| match e {
            Open::Macro => None,
            Open::Module => Some(None),
            Open::Block(i) => Some(Some(*i)),
        })?
    };
    let mut out: Vec<Option<usize>> = Vec::new();
    for &at in braces {
        while out.len() < kws.len() && kws[out.len()] < at {
            out.push(innermost(&open));
        }
        if b[at] == b'{' {
            let in_macro = matches!(open.last(), Some(Open::Macro));
            open.push(if mod_opens.contains(&at) {
                Open::Module
            } else if in_macro || is_rust_macro_brace(text, at) {
                Open::Macro
            } else {
                blocks.push(RustUseScope { open: at, close: text.len() });
                Open::Block(blocks.len() - 1)
            });
            continue;
        }
        if let Open::Block(i) = open.pop()? {
            blocks[i].close = at;
        }
    }
    if !open.is_empty() {
        return None;
    }
    while out.len() < kws.len() {
        out.push(innermost(&open));
    }
    Some(out.into_iter().map(|i| i.map(|i| blocks[i])).collect())
}
