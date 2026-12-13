//! A call's argument text split at its top-level commas (fork 4fdda779
//! src/resolution/frameworks/express.ts:469-502).

use regex::Regex;
use std::sync::LazyLock;

// express.ts:487. A type-argument list, up to one level of nesting, followed by the call's `(`.
static GENERIC_CALL: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^<[^()<>]*(?:<[^()<>]*>[^()<>]*)*>\s*\(").ok());

/// `args` split at the commas outside brackets, each piece as (byte offset into `args`, text); a trailing comma
/// leaves an empty last piece. Quoted text is skipped to its closing quote (a `\` skips the byte after it). A `<`
/// right after a word character or `$` that opens a type-argument list before a call (`asyncHandler<Req, Res>(`) is
/// skipped up to that call's `(`, so its commas split nothing; any other `<` is a plain character.
pub(crate) fn top_level_args(args: &str) -> Vec<(usize, &str)> {
    let b = args.as_bytes();
    let mut out = Vec::new();
    let mut depth = 0isize;
    let mut start = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            q @ (b'"' | b'\'' | b'`') => i = quote_close(b, i, q),
            b'<' => i += generic_skip(args, i),
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                out.push((start, &args[start..i]));
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push((start, &args[start..]));
    out
}

/// Offset of the quote closing the one at `i`, or the end of `b` (express.ts:476-483).
fn quote_close(b: &[u8], mut i: usize, q: u8) -> usize {
    i += 1;
    while i < b.len() && b[i] != q {
        if b[i] == b'\\' {
            i += 1;
        }
        i += 1;
    }
    i
}

/// How far to advance from the `<` at `i` so the next byte read is the call's `(`: 0 unless the `<` follows a word
/// character or `$` and opens a type-argument list before a call (express.ts:485-492).
fn generic_skip(args: &str, i: usize) -> usize {
    let after_word = i > 0 && {
        let prev = args.as_bytes()[i - 1];
        prev.is_ascii_alphanumeric() || prev == b'_' || prev == b'$'
    };
    if !after_word {
        return 0;
    }
    GENERIC_CALL.as_ref().and_then(|re| re.find(&args[i..])).map_or(0, |m| m.len() - 2)
}
