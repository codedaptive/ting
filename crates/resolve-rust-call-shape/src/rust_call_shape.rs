//! `rust_call_shape`: the Rust half of the fork's original-source `rustGoCallShape` guard.

use crate::rust_call_receiver_name::rust_call_receiver_name;
use crate::rust_tuple_receiver::rust_tuple_receiver;
use crate::rust_call_shape_kind::RustCallShapeKind;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_cache::cached_regex::ALWAYS_COMPILES_UP_TO;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_cache::owned_captures;
use resolve_base_text::rust_byte_column;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;
use regex::Regex;
use std::sync::Arc;

fn matched_start(line: &str, at: &Regex) -> Option<usize> {
    at.captures(line)?.get(1).map(|m| m.start())
}

fn shape_at(line: &str, start: usize) -> RustCallShapeKind {
    let before = &line[..start];
    if before.trim_end().ends_with("::") {
        return RustCallShapeKind::Path;
    }
    if !before.trim_end().ends_with('.') {
        return RustCallShapeKind::Bare;
    }
    let receiver = owned_captures(r"\?\s*\.\s*$", before)
        .map_or(before, |m| &before[..before.len() - m[0].len()]);
    // Removing `? .` preserves preceding spaces; without a dot suffix they also end the tuple reading.
    RustCallShapeKind::Chained(
        if (receiver.ends_with(')') || receiver.trim_end().ends_with('.'))
            && rust_tuple_receiver(receiver)
        {
            "()".to_string()
        } else {
            rust_call_receiver_name(receiver)
        },
    )
}

fn continuation(lines: &[String], head: usize, at: &Regex) -> Option<RustCallShapeKind> {
    // The extractor locates later chain links at their head; inspect at most the fork's next twenty lines.
    for line in lines.iter().skip(head + 1).take(20) {
        if !line.trim_start().starts_with('.') {
            continue;
        }
        let Some(start) = matched_start(line, at) else {
            continue;
        };
        if line[..start].trim() == "." {
            return Some(RustCallShapeKind::Chained(rust_call_receiver_name(
                lines[head].trim_end().trim_end_matches(['?', ';']),
            )));
        }
        return Some(shape_at(line, start));
    }
    None
}

/// The call of `name` anywhere on a line, the name in group 1: not inside a longer word, followed by `(`, `::<` or
/// `!`.
fn call_pattern(name: &str) -> Option<Arc<Regex>> {
    cached_regex(&format!(
        r"(?:^|[^A-Za-z0-9_$])({})\s*(?:\(|::<|!)",
        regex::escape(name)
    ))
}

/// Only plain Rust call names need a shared-shape guard. Graph columns stay UTF-16; this reader alone converts the
/// original line's column to a byte boundary, before slicing. Missing source or an unlocated call adds no constraint.
/// The name written at the reference's column decides with no pattern built, unless the name is longer than
/// `ALWAYS_COMPILES_UP_TO` (then its pattern must compile); otherwise `call_pattern` finds the call on the line or in
/// the chain links below it.
pub fn rust_call_shape(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<RustCallShapeKind> {
    if r.language != Language::Rust || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return None;
    }
    let name = &r.reference_name;
    owned_captures(r"^[A-Za-z_][A-Za-z0-9_]*$", name)?;
    let lines = file_lines(ctx, &r.file_path)?;
    let head = usize::try_from(r.line).ok()?.checked_sub(1)?;
    let line = lines.get(head)?;
    let column = rust_byte_column(line, r.column);
    if line[column..].starts_with(name.as_str()) {
        // A name whose pattern may not compile (`ALWAYS_COMPILES_UP_TO`) compiles it: a failed compile answers `None`.
        return (name.len() <= ALWAYS_COMPILES_UP_TO || call_pattern(name).is_some())
            .then(|| shape_at(line, column));
    }
    let at = call_pattern(name)?;
    match matched_start(line, &at) {
        Some(start) => Some(shape_at(line, start)),
        None => continuation(&lines, head, &at),
    }
}
