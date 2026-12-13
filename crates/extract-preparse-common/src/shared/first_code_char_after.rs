//! `first_code_char_after`: the fork's `firstCodeCharAfter`.

use ::source_files::js::js_trim;

/// The first unit of code in `lines` (from the first), past blank lines and comments; None at the end of the file.
pub(crate) fn first_code_char_after(lines: &[&[u8]]) -> Option<u8> {
    let mut in_block = false;
    for line in lines {
        let mut text: &[u8] = js_trim(line);
        loop {
            if in_block {
                match text.windows(2).position(|w| w == b"*/") {
                    None => {
                        text = b"";
                        break;
                    }
                    Some(end) => {
                        text = js_trim(&text[end + 2..]);
                        in_block = false;
                    }
                }
            }
            if text.starts_with(b"//") {
                text = b"";
            } else if text.starts_with(b"/*") {
                in_block = true;
                text = &text[2..];
                continue;
            }
            break;
        }
        if let Some(&first) = text.first() {
            return Some(first);
        }
    }
    None
}
