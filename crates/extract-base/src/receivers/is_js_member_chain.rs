//! The dotted JS-identifier chain shape the pinned TS/JS and Python call paths test.

/// Whether `text` is JS identifiers joined by `.` with at least `min_dots` dots: the pinned
/// `/^[A-Za-z_$][\w$]*(?:\.[A-Za-z_$][\w$]*){min_dots,}$/` (f2b04c92 tree-sitter.ts:703, 6332, 6381).
pub fn is_js_member_chain(text: &str, min_dots: usize) -> bool {
    let segments: Vec<&str> = text.split('.').collect();
    segments.len() > min_dots
        && segments.iter().all(|segment| {
            let mut chars = segment.chars();
            chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
                && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
        })
}
