//! `vb_local_binding`: the statement above a VB.NET reference that binds a name.

use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use regex::Regex;

use crate::vb_scope_start_line::vb_scope_start_line;
use resolve_vbnet_source::vb_code_lines;
use resolve_vbnet_types::{VbBinding, vb_binding_on};

/// A word of the fork's word index (`wordLines`, vbnet-receivers.ts:351-376).
static WORD: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"[A-Za-z_][A-Za-z0-9_]*").ok());

/// The nearest statement at or above a reference's line, and not above its scope's start (`vb_scope_start_line`),
/// that binds `name` (`vb_binding_on` over the line's code), with its 1-based line (fork `localBinding`,
/// vbnet-receivers.ts:381-418). A line counts only when the lowercased name is one of its lowercased words, as the
/// fork's word index requires. The fork finds the line through that index; scanning upward from the reference's line
/// to the scope's start gives the same line.
pub fn vb_local_binding(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<(VbBinding, u32)> {
    let word = WORD.as_ref()?;
    let lower = name.to_lowercase();
    let lines = vb_code_lines(&r.file_path, ctx);
    let last = (r.line as usize).checked_sub(1)?.min(lines.len().checked_sub(1)?);
    let start = vb_scope_start_line(r, ctx);
    (start..=last).rev().find_map(|i| {
        let code = &lines[i];
        if !word.find_iter(&code.to_lowercase()).any(|w| w.as_str() == lower) {
            return None;
        }
        vb_binding_on(code, name).map(|binding| (binding, i as u32 + 1))
    })
}
