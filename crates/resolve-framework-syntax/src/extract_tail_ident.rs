//! The last identifier of a handler expression such as `pkg.Sub.handler` or `controller.list`, shared by the Go
//! and Express route extractors (fork 4fdda779 src/resolution/frameworks/go.ts:181-186 and express.ts:13-17, the
//! same function in both).

/// `expr` without whitespace and one trailing `()`, then its identifier after the last `.` (or the whole text).
/// This is the fork's `(?:\.|^)([A-Za-z_][A-Za-z0-9_]*)$`: the identifier holds no `.`, so it is exactly that
/// last segment.
pub fn extract_tail_ident(expr: &str) -> Option<String> {
    let cleaned: String = expr.chars().filter(|c| !c.is_whitespace()).collect();
    let cleaned = cleaned.strip_suffix("()").unwrap_or(&cleaned);
    let tail = cleaned.rsplit('.').next()?;
    let mut chars = tail.chars();
    let starts = chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
    (starts && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')).then(|| tail.to_string())
}
