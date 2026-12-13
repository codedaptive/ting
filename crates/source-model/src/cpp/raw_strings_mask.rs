//! `RawStrings::mask`: the fork's `maskCppRawStrings`.

use super::{literal_end, RawStrings};
use crate::js::is_word;
use crate::js::js_view;

impl RawStrings {
    /// Mask the raw string literals of `units`. The scan skips `//` and `/* */` comments and ordinary string and
    /// character literals before looking for a raw opener (`u8R"x(`, `LR"(`, … with a delimiter of at most 16
    /// units, none a space, parenthesis or backslash), as the fork's regex does; a literal runs to its `)x"` closer,
    /// or to the end of the text when it has none.
    pub fn mask(units: &[u16]) -> RawStrings {
        let original = units.to_vec();
        if !units.windows(2).any(|w| w == [u16::from(b'R'), u16::from(b'"')]) {
            return RawStrings {
                masked: original.clone(),
                original,
                spans: Vec::new(),
            };
        }
        let view = js_view(units);
        let mut spans = Vec::new();
        let mut at = 0;
        while at < view.len() {
            if view[at..].starts_with(b"//") {
                at += view[at..]
                    .iter()
                    .position(|&b| b == b'\r' || b == b'\n')
                    .unwrap_or(view.len() - at);
            } else if view[at..].starts_with(b"/*") {
                at = view[at + 2..]
                    .windows(2)
                    .position(|w| w == b"*/")
                    .map_or(view.len(), |k| at + 2 + k + 2);
            } else if let Some((open_end, delimiter)) = raw_opener(&view, at) {
                let mut closer = vec![b')'];
                closer.extend_from_slice(delimiter);
                closer.push(b'"');
                let end = view[open_end..]
                    .windows(closer.len())
                    .position(|w| w == closer.as_slice())
                    .map_or(view.len(), |k| open_end + k + closer.len());
                spans.push((at, end));
                at = end;
            } else if let Some(end) = literal_end(&view, at) {
                at = end;
            } else {
                at += 1;
            }
        }
        let mut masked = original.clone();
        for &(start, end) in &spans {
            for unit in &mut masked[start..end] {
                if *unit != u16::from(b'\r') && *unit != u16::from(b'\n') {
                    *unit = 0;
                }
            }
        }
        RawStrings {
            masked,
            original,
            spans,
        }
    }
}

/// `\b(?:u8|[LuU])?R"(delimiter)\(` at `at`: past the `(`, and the delimiter.
fn raw_opener(view: &[u8], at: usize) -> Option<(usize, &[u8])> {
    if at > 0 && is_word(view[at - 1]) {
        return None;
    }
    let quote = if view[at..].starts_with(b"u8R\"") {
        at + 3
    } else if matches!(view[at], b'L' | b'u' | b'U') && view[at + 1..].starts_with(b"R\"") {
        at + 2
    } else if view[at..].starts_with(b"R\"") {
        at + 1
    } else {
        return None;
    };
    let start = quote + 1;
    let mut i = start;
    while i < view.len() && i - start <= 16 {
        match view[i] {
            b'(' => return Some((i + 1, &view[start..i])),
            b' ' | b'\t' | 0x0B | 0x0C | b'\r' | b'\n' | b')' | b'\\' => return None,
            _ => i += 1,
        }
    }
    None
}
