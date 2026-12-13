//! `read_directive_tokens`: the tokens of one Dart directive.

use crate::directive_token::DirectiveToken;
use crate::identifier_at::identifier_at;
use crate::read_dart_string::read_dart_string;
use crate::skip_group::skip_group;
use crate::skip_trivia::skip_trivia;

/// Past this many tokens the text is no directive (fork `dart-libraries.ts:211`).
const MAX_TOKENS: usize = 2000;

/// The tokens of a directive, from byte `i` just past its keyword to its `;`, and the index past that `;` (fork
/// `readDirectiveTokens`, `dart-libraries.ts:207-238`). `None` when a body (`{`, `}`, `=>`) comes first, as in a
/// function named `part`, when the source ends, or past 2000 tokens.
pub fn read_directive_tokens(src: &str, mut i: usize) -> Option<(Vec<DirectiveToken>, usize)> {
    let b = src.as_bytes();
    let mut tokens = Vec::new();
    loop {
        i = skip_trivia(src, i);
        if i >= b.len() || tokens.len() > MAX_TOKENS {
            return None;
        }
        match b[i] {
            b';' => return Some((tokens, i + 1)),
            b'{' | b'}' => return None,
            b'=' if b.get(i + 1) == Some(&b'>') => return None,
            _ => {}
        }
        if let Some((value, end)) = read_dart_string(src, i) {
            tokens.push(DirectiveToken::Str(value));
            i = end;
        } else if b[i] == b'(' {
            // A configuration condition: `(dart.library.io)`, `(dart.library.js_interop == 'true')`.
            i = skip_group(src, i, b'(', b')')?;
            tokens.push(DirectiveToken::Condition);
        } else if let Some(word) = identifier_at(src, i) {
            tokens.push(DirectiveToken::Word(word.to_owned()));
            i += word.len();
        } else {
            let c = src.get(i..).and_then(|rest| rest.chars().next())?;
            tokens.push(DirectiveToken::Punctuation(c));
            i += c.len_utf8();
        }
    }
}
