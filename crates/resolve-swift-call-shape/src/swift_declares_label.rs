//! `swift_declares_label`: does a Swift method take the label a call gives first?

use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// Argument labels the standard library's collection and string methods take (fork `SWIFT_STD_LABELS`): a call giving
/// one of them proves nothing about whose method it is.
const STD_LABELS: [&str; 20] = [
    "contentsOf",
    "where",
    "by",
    "at",
    "keepingCapacity",
    "separator",
    "forKey",
    "of",
    "into",
    "in",
    "options",
    "maxSplits",
    "omittingEmptySubsequences",
    "with",
    "after",
    "before",
    "upTo",
    "through",
    "offsetBy",
    "default",
];

/// Whether `n`'s declaration takes the argument label a call gives first (fork `swiftDeclaresLabel`):
/// `func contains(jpeg marker: JPEGMarker)` for `data.kf.contains(jpeg: .SOF2)`. Labels are part of a Swift method's
/// name, so one the standard library's namesakes never take identifies the project's. Read from the declaration's first
/// four lines.
pub(crate) fn swift_declares_label(n: &Node, label: &str, ctx: &dyn ResolutionContext) -> bool {
    if label.is_empty() || STD_LABELS.contains(&label) {
        return false;
    }
    let Some(text) = ctx.read_file(&n.file_path) else {
        return false;
    };
    let first = (n.start_line as usize).saturating_sub(1);
    let head: Vec<&str> = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .skip(first)
        .take(4)
        .collect();
    // Built from the method name and the label, compiled once per pattern through `cached_regex`.
    let pattern = format!(
        r"(?-u:\b)func\s+{}\s*(?:<[^>]*>)?\s*\(\s*{}(?-u:\b)",
        regex::escape(&n.name),
        regex::escape(label)
    );
    cached_regex(&pattern).is_some_and(|re| re.is_match(&head.join(" ")))
}
