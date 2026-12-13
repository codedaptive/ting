//! `use_tree_words`: the identifiers, root and globbed modules of a `use` tree.

use std::sync::OnceLock;

use regex::Regex;

fn root_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\s*(?:::)?([A-Za-z_][A-Za-z0-9_]*)").expect("literal regex"))
}

fn glob_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"([A-Za-z0-9_]+)\s*::\s*(?:\{[^}]*)?\*").expect("literal regex"))
}

/// What the fork reads of a `use` tree by pattern: its root (the first segment, `""` for none), every identifier in it
/// (`/[A-Za-z_]\w*/g`), and the module before each glob (`/(\w+)\s*::\s*(?:\{[^}]*)?\*/g`: `super` of `super::*`,
/// `sync` of `sync::{watch, *}`).
pub(crate) fn use_tree_words(tree: &str) -> (String, Vec<String>, Vec<String>) {
    let root = root_re().captures(tree).and_then(|c| c.get(1)).map_or("", |m| m.as_str());
    let b = tree.as_bytes();
    let mut idents = Vec::new();
    let mut p = 0;
    while p < b.len() {
        if !(b[p].is_ascii_alphabetic() || b[p] == b'_') {
            p += 1;
            continue;
        }
        let mut e = p + 1;
        while e < b.len() && (b[e].is_ascii_alphanumeric() || b[e] == b'_') {
            e += 1;
        }
        idents.push(tree[p..e].to_string());
        p = e;
    }
    let globs = glob_re().captures_iter(tree).filter_map(|c| Some(c.get(1)?.as_str().to_string())).collect();
    (root.to_string(), idents, globs)
}
