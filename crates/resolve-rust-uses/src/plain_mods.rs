//! `plain_mods`: the modules a file declares out of line with no `#[path]` of their own.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use regex::Regex;

use crate::path_mods::path_mod_re;

fn mod_decl_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\bmod\s+(?:r#)?([A-Za-z_][A-Za-z0-9_]*)\s*;").expect("literal regex"))
}

/// The modules blanked `text` declares as `mod name;` with no `#[path]` of their own: the files the regular rules
/// name (fork 4fdda779 name-matcher.ts:9848-9855). A declaration is a `#[path]` one when its `mod` keyword is the one
/// a `path_mod_re` match ends on.
pub fn plain_mods(text: &str) -> BTreeSet<String> {
    let path_mod_at: BTreeSet<usize> = path_mod_re()
        .captures_iter(text)
        .filter_map(|c| {
            let (whole, name) = (c.get(0)?, c.get(1)?);
            let head = &text[whole.start()..name.start()];
            let head = head.strip_suffix("r#").unwrap_or(head).trim_end();
            Some(whole.start() + head.len() - "mod".len())
        })
        .collect();
    mod_decl_re()
        .captures_iter(text)
        .filter_map(|c| {
            let (whole, name) = (c.get(0)?, c.get(1)?);
            (!path_mod_at.contains(&whole.start())).then(|| name.as_str().to_string())
        })
        .collect()
}
