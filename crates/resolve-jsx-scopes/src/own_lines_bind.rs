//! `own_lines_bind`: whether the lines a file or a top-level value owns declare a name (4fdda779
//! callback-synthesizer.ts:2276-2284).

use shared_text::is_js_whitespace as is_js_space;

use resolve_jsx_syntax::occurrences;

/// Whether `src`, the lines a file or top-level value owns (#2587), declares `name` (`const Card = vi.fn()` in a
/// test callback): the fork's `/\b(?:const|let|var)\s+NAME\b(?!\s*[,\]}])/`, read by hand because the `regex`
/// crate has no lookahead. A name followed by `,`, `]` or `}` is a pattern's element, not this declaration.
pub fn own_lines_bind(name: &str, src: &str) -> bool {
    let word = |b: Option<&u8>| b.is_some_and(|&b| b.is_ascii_alphanumeric() || b == b'_');
    let bytes = src.as_bytes();
    occurrences(src, name, 0, src.len()).any(|at| {
        let end = at + name.len();
        if word(bytes.get(end)) {
            return false;
        }
        let head = src[..at].trim_end_matches(is_js_space);
        let declared = head.len() < at
            && ["const", "let", "var"].iter().any(|keyword| {
                head.strip_suffix(keyword)
                    .is_some_and(|before| !word(before.as_bytes().last()))
            });
        let after = src[end..].trim_start_matches(is_js_space);
        declared && !after.starts_with([',', ']', '}'])
    })
}
