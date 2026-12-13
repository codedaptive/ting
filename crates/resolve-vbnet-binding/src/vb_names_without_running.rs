//! `vb_names_without_running`: whether a VB.NET reference names a method without running it.

use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use regex::Regex;

/// `AddressOf ` or `NameOf(` ending the text before a reference.
static NAMES_ONLY: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:AddressOf\s+|NameOf\s*\(\s*)$").ok());

/// Whether a reference names a method without running it, `AddressOf Type.Method` or `NameOf(Type.Method)` (fork
/// `namesWithoutRunning`, vbnet-receivers.ts:1590-1594): the reference's raw line, up to its 0-based column, ends in
/// `AddressOf ` or `NameOf(`. False when the line cannot be read.
pub fn vb_names_without_running(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    let line = ctx
        .read_lines(&r.file_path)
        .and_then(|lines| lines.get((r.line as usize).checked_sub(1)?).cloned())
        .unwrap_or_default();
    let mut end = (r.column as usize).min(line.len());
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    NAMES_ONLY.as_ref().is_some_and(|re| re.is_match(&line[..end]))
}
