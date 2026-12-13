//! `php_self_receiver`: how a bare PHP method name was written at its call site.

use crate::php_self_via::PhpSelfVia;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{EdgeKind, Language, ReferenceKind};

/// How PHP `calls` reference `r` to a plain name (`^\w+$`) was written on `line`, the text of its line (fork
/// `phpSelfReceiver`, `name-matcher.ts:9177-9190`): `\$this\s*\??->\s*name\s*\(` (`$this`, optional whitespace, an
/// optional `?`, the arrow, then the name and its `(`, whitespace allowed around each), `self::name(` or
/// `static::name(` give `SelfOwn`, `parent::name(` gives `Parent` (each `::` with optional whitespace around it and
/// before the `(`), anything else (or an empty line) `None`. A line the file lacks is the caller's `None`. The name
/// goes into the patterns unescaped, as the fork's does; it is word characters only.
pub fn php_self_receiver(r: &UnresolvedRef, line: &str) -> Option<PhpSelfVia> {
    let name = r.reference_name.as_str();
    if r.language != Language::Php
        || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
        || name.is_empty()
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return None;
    }
    if line.is_empty() {
        return None;
    }
    let own = format!(r"\$this\s*\??->\s*{name}\s*\(|(?-u:\b)(?:self|static)\s*::\s*{name}\s*\(");
    if cached_regex(&own)?.is_match(line) {
        return Some(PhpSelfVia::SelfOwn);
    }
    let parent = format!(r"(?-u:\b)parent\s*::\s*{name}\s*\(");
    cached_regex(&parent)?.is_match(line).then_some(PhpSelfVia::Parent)
}
