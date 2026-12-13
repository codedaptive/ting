//! `jvm_local_receiver_type`: a Java, Kotlin or Scala receiver's type, read from a local or parameter declaration.

use regex::Regex;
use std::sync::Arc;

use crate::jvm_type_name::jvm_type_name;
use resolve_receiver_patterns::enclosing_scope_start_line;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;

/// A type's optional type arguments (one level of nesting) and array ranks (fork `TYPE_ARGS`,
/// `name-matcher.ts:22444`; `receiver_type`'s copy in `class_member_type` is private to that file).
const TYPE_ARGS: &str = r"(?:<[^;=(){}<>]*(?:<[^;=(){}<>]*>[^;=(){}<>]*)*>)?\s*(?:\[[\s,]*\]\s*)*";

/// A generated or minified line is no human-written declaration; the fork skips it unread.
const MAX_LINE_LEN: usize = 10_000;

/// The capitalized words a Kotlin or Scala capture can be without being a type (the fork's `NON_TYPE_RECEIVER_TOKENS`
/// that start capitalized, as the captures do).
const NON_TYPES: [&str; 3] = ["None", "True", "False"];

/// The fork's local-declaration patterns for `receiver` (`buildLocalReceiverTypePatterns`,
/// `name-matcher.ts:22799-22811,22872-22876`), in its order; each captures the type in group 1.
fn patterns(language: Language, receiver: &str) -> Option<Vec<Arc<Regex>>> {
    let r = regex::escape(receiver);
    let sources = match language {
        Language::Java => vec![
            format!(r"\b{r}\b\s*=\s*new\s+([A-Za-z_][\w.]*)"),
            format!(r"\b((?:[a-z_$][\w$]*\.)*[A-Z][\w.]*)\s*{TYPE_ARGS}\s+{r}\b\s*[=;,)]"),
            format!(
                r"\bfor\s*\(\s*(?:final\s+)?((?:[a-z_$][\w$]*\.)*[A-Z][\w.]*)\s*{TYPE_ARGS}\s+{r}\s*:"
            ),
        ],
        Language::Kotlin => vec![
            format!(r"\b{r}\b\s*=\s*([A-Z][\w.]*)\s*\("),
            format!(r"\b{r}\b\s*:\s*([A-Z][\w.]*)"),
        ],
        Language::Scala => vec![
            format!(r"\b{r}\b\s*=\s*(?:new\s+)?([A-Z][\w.]*)"),
            format!(r"\b{r}\b\s*:\s*([A-Z][\w.]*)"),
        ],
        _ => return None,
    };
    sources.iter().map(|s| cached_regex(s)).collect()
}

/// The type a Kotlin or Scala capture names (the fork's `normalizeInferredTypeName` on a `[A-Z][\w.]*` capture,
/// which holds no type arguments): its last `.` segment.
fn simple_name(raw: &str) -> Option<String> {
    let last = raw.split('.').filter(|s| !s.is_empty()).last()?;
    (!NON_TYPES.contains(&last)).then(|| last.to_owned())
}

/// The type the nearest declaration of `receiver` gives it (fork `inferLocalReceiverType`,
/// `name-matcher.ts:23472-23700`, its pattern scan): the file's lines from the call back to the start of the function
/// around it (`enclosing_scope_start_line`), nearest first, so a same-named variable of a function above is not read;
/// on each line the first pattern that captures a type, in pattern order. A Java capture is spelled by
/// `jvm_type_name` (package and class chain kept); a Kotlin or Scala one is its last segment. `None` for any other
/// language, or when no line in scope declares the receiver.
pub(crate) fn jvm_local_receiver_type(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let patterns = patterns(r.language, receiver)?;
    let lines = file_lines(ctx, &r.file_path)?;
    let call = (r.line.max(1) as usize - 1).min(lines.len().checked_sub(1)?);
    let start = enclosing_scope_start_line(r, ctx).max(1) as usize - 1;
    (start..=call).rev().find_map(|i| {
        let line = &lines[i];
        if line.len() > MAX_LINE_LEN || !line.contains(receiver) {
            return None;
        }
        patterns.iter().find_map(|p| {
            let raw = p.captures(line)?.get(1)?.as_str();
            match r.language {
                Language::Java => jvm_type_name(raw),
                _ => simple_name(raw),
            }
        })
    })
}
