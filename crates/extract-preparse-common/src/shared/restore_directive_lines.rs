//! `restore_directive_lines`: the fork's `restoreDirectiveLines`.

use ::source_files::js::is_js_space;
use ::source_files::js::js_view;
use ::source_files::js::line_ranges;

/// `blanked` with each preprocessor directive line of `original` (and each `\` continuation line of one) copied
/// back. The token blanks match on shape, not context, so a macro name inside a directive gets blanked too, and
/// `#define FMT_API FMT_VISIBILITY("default")` would lose its name, a parse error. tree-sitter stores a `#define`
/// body as raw text, so a blank there can only break the directive. Lines are matched by index, as the fork splits
/// both texts at `\n`.
pub fn restore_directive_lines(original: &[u16], blanked: &[u16]) -> Vec<u16> {
    if blanked == original || !original.contains(&u16::from(b'#')) {
        return blanked.to_vec();
    }
    let o_view = js_view(original);
    let o_lines = line_ranges(&o_view);
    let b_lines = line_ranges(&js_view(blanked));
    let mut lines: Vec<&[u16]> = b_lines.iter().map(|&(s, e)| &blanked[s..e]).collect();
    let mut continuation = false;
    for (i, &(s, e)) in o_lines.iter().enumerate().take(lines.len()) {
        let line = &o_view[s..e];
        let lead = line.iter().take_while(|&&b| b == b' ' || b == b'\t').count();
        let is_directive = continuation || line.get(lead) == Some(&b'#');
        if is_directive {
            lines[i] = &original[s..e];
        }
        let body = line.strip_suffix(b"\r").unwrap_or(line);
        let trailing = body.iter().rev().take_while(|&&b| is_js_space(b)).count();
        continuation = is_directive && body[..body.len() - trailing].ends_with(b"\\");
    }
    lines.join(&u16::from(b'\n'))
}
