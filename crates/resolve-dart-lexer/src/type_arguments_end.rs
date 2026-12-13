//! `type_arguments_end`: where a type-argument list closes.

use crate::is_space::is_space;
use crate::is_word_char::is_word_char;

/// The offset of the `>` closing a type-argument list opened at `open`, or `None` if what follows is not one (fork
/// `typeArgumentsEnd`, `dart-local-scope.ts:660-676`): only words, blanks, `.`, `,`, `?` and balanced `()` / `{}`
/// inside, a `>` after `=` (`=>`, `>=`) ends the search, and within 400 bytes of `open`. The fork counts those 400 in
/// UTF-16 units: the two differ only where a blanked comment inside the list held non-ASCII text.
pub(crate) fn type_arguments_end(code: &[u8], open: usize) -> Option<usize> {
    let mut angles = 0_i32;
    let mut parens = 0_i32;
    for (i, &ch) in code.iter().enumerate().take(open + 400).skip(open) {
        match ch {
            b'<' => angles += 1,
            b'>' if code[i - 1] == b'=' => return None,
            b'>' => {
                angles -= 1;
                if angles == 0 {
                    return (parens == 0).then_some(i);
                }
            }
            b'(' | b'{' => parens += 1,
            b')' | b'}' => {
                parens -= 1;
                if parens < 0 {
                    return None;
                }
            }
            _ if is_word_char(ch) || is_space(ch) || matches!(ch, b'.' | b',' | b'?') => {}
            _ => return None,
        }
    }
    None
}
