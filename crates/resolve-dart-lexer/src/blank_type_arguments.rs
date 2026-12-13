//! `blank_type_arguments`: the code with its type-argument lists blanked.

use crate::is_word_char::is_word_char;
use crate::skip_space::skip_space;
use crate::type_arguments_end::type_arguments_end;

/// The code with type-argument lists blanked to spaces, newlines kept (fork `blankTypeArguments`,
/// `dart-local-scope.ts:632-658`): `Map<String, int>`, `<T>(x) =>`, `<int>[]`, so their commas never end an argument
/// and their angle brackets never read as comparisons. A `<` opens one when it follows a name with no space
/// (`List<int>`), or when what it closes is followed by `(`, `[`, `{` or `.` (a generic function or a typed literal),
/// and everything inside is type syntax.
pub fn blank_type_arguments(code: &[u8]) -> Vec<u8> {
    let mut out = code.to_vec();
    let next_angle = |from: usize| code.get(from..).and_then(|rest| rest.iter().position(|&c| c == b'<')).map(|p| from + p);
    let mut open = next_angle(0);
    while let Some(at) = open {
        let list = type_arguments_end(code, at).filter(|&end| {
            let glued = at.checked_sub(1).is_some_and(|p| is_word_char(code[p]));
            glued || matches!(code.get(skip_space(code, end + 1)), Some(b'(' | b'[' | b'{' | b'.'))
        });
        let Some(end) = list else {
            open = next_angle(at + 1);
            continue;
        };
        for c in &mut out[at..=end] {
            if *c != b'\n' && *c != b'\r' {
                *c = b' ';
            }
        }
        open = next_angle(end + 1);
    }
    out
}
