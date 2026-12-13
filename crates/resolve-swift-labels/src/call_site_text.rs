//! `call_site_text`: the text of a call site, from its column over up to a dozen lines.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::source_text::rust_byte_column;

/// The lines of `file` from line `line` (1-based) over up to a dozen, joined by `\n` with each line's `\r` dropped,
/// read from `column` UTF-16 units into the joined window, as the fork reads it (name-matcher `lines.slice(line - 1,
/// line + 11).join('\n')` in `cppParenListAfter` (:33130), indexed from the column in `cppOpeningParenAfter` (:33139),
/// and `isSwiftStdNameKept`'s `.slice(Math.max(0, ref.column))` (:7619)); a column inside a surrogate pair moves back
/// to the character's start, where the fork would cut a lone surrogate, and one past the end reads the empty string.
/// `None` when the file cannot be read.
pub fn call_site_text(file: &str, line: u32, column: u32, ctx: &dyn ResolutionContext) -> Option<String> {
    let text = ctx.read_file(file)?;
    let mut window = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .skip((line as usize).saturating_sub(1))
        .take(12)
        .collect::<Vec<&str>>()
        .join("\n");
    Some(window.split_off(rust_byte_column(&window, column)))
}
