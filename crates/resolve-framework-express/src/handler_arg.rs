//! Which argument of a route call is its handler (fork 4fdda779 src/resolution/frameworks/express.ts:527-541).

use crate::match_delim::match_delim;
use crate::top_level_args::top_level_args;

/// The handler among a route call's argument text `args`, as (byte offset into `args`, text): the last non-blank
/// top-level argument once trailing options objects (`{ cache: true }`) are dropped, keeping at least one
/// argument. A trailing array (`[validate, ctrl.create]`) stands for its last element; an empty or unclosed one is
/// dropped, and the argument before it is the handler. `None` when nothing is left.
pub(crate) fn handler_arg(args: &str) -> Option<(usize, &str)> {
    let mut parts: Vec<(usize, &str)> =
        top_level_args(args).into_iter().filter(|(_, text)| !text.trim().is_empty()).collect();
    while parts.len() > 1 && parts.last().is_some_and(|(_, text)| text.trim_start().starts_with('{')) {
        parts.pop();
    }
    let (start, text) = *parts.last()?;
    let array_at = text.len() - text.trim_start().len();
    if !text[array_at..].starts_with('[') {
        return Some((start, text));
    }
    parts.pop();
    let inner = match_delim(text, array_at, b'[', b']').and_then(|close| {
        top_level_args(&text[array_at + 1..close]).into_iter().rfind(|(_, item)| !item.trim().is_empty())
    });
    inner.map(|(at, item)| (start + array_at + 1 + at, item)).or_else(|| parts.pop())
}
