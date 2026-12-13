//! `path_mods`: the modules a file declares with a `#[path]` of their own.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use regex::Regex;

/// A module declaration under a `#[path]` or `#[cfg_attr(…, path …)]`, its name in group 1 (fork 4fdda779
/// name-matcher.ts:9848); `plain_mods` reads it too, to know which `mod` keywords it covers.
pub(crate) fn path_mod_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(concat!(
            r"#\[\s*(?:cfg_attr\s*\([^\]]*\bpath|path)\s*=[^\]]*\]\s*(?:#!?\[[^\]]*\]\s*)*",
            r"(?:pub(?:\([^)]*\))?\s+)?mod\s+(?:r#)?([A-Za-z_][A-Za-z0-9_]*)"
        ))
        .expect("literal regex")
    })
}

/// The modules `text` declares under a `#[path = "…"]` (or a `#[cfg_attr(…, path = "…")]`) of their own, whose file
/// their name cannot tell: tokio's `#[path = "atomic_u64_native.rs"] mod imp;`, `#[cfg_attr(docsrs, path = "…")] pub
/// mod de;`.
pub fn path_mods(text: &str) -> BTreeSet<String> {
    path_mod_re().captures_iter(text).filter_map(|c| Some(c.get(1)?.as_str().to_string())).collect()
}
