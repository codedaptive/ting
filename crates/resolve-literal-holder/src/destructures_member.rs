//! `destructures_member`: whether a file destructures a member off an object's path (fork name-matcher.ts:15894).

use regex::Regex;
use std::sync::LazyLock;

use resolve_base_text::is_js_word_char;
use resolve_base_text::is_plain_identifier;
use resolve_base_model::context::ResolutionContext;
use ::strip_comments_strings::blank_string_contents;
use ::strip_comments_languages::{strip_comments_for_regex, CommentLang};

/// `{ … } = App` or `= window.App.utils`: a pattern destructured off a plain path (fork `DESTRUCTURED_OFF_PATH`,
/// name-matcher.ts:15880), without its two lookaheads, which `off_whole_path` checks: the `regex` crate has none.
/// `\w` spelled out: JavaScript's is ASCII-only.
static DESTRUCTURED_OFF_PATH: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(
        r"\{([^{}]*)\}\s*=\s*(?:(?:window|globalThis)\s*\.\s*)?([A-Za-z_$][0-9A-Za-z_$]*(?:\s*\.\s*[A-Za-z_$][0-9A-Za-z_$]*)*)",
    )
});

/// A `}` then `=` with only space and comments between, anchored at the `}` (fork `CLOSE_THEN_ASSIGN`,
/// name-matcher.ts:15887): its block comment written without the lookahead, and its `(?!=)` checked by
/// `closes_then_assigns`.
static CLOSE_THEN_ASSIGN: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^\}(?:\s|/\*[^*]*\*+(?:[^*/][^*]*\*+)*/|//[^\n]*\n)*="));

/// Whether the raw text holds a `}` then a lone `=` (the fork's `CLOSE_THEN_ASSIGN.test(source)`): what any
/// destructuring pattern holds, so a file without one is never blanked.
fn closes_then_assigns(source: &str) -> bool {
    let Ok(close) = CLOSE_THEN_ASSIGN.as_ref() else {
        return false;
    };
    source.match_indices('}').any(|(at, _)| {
        close
            .find(&source[at..])
            .is_some_and(|m| source.as_bytes().get(at + m.end()) != Some(&b'='))
    })
}

/// The fork's two lookaheads after the path (`(?![\w$])(?!\s*[.(\[])`): the path is not followed by a word
/// character, nor, after any whitespace, by `.`, `(` or `[`. The match is greedy, so where the fork's backtracking
/// would try a shorter path, that path is followed by one of those and fails too.
fn off_whole_path(rest: &str) -> bool {
    !rest.starts_with(is_js_word_char)
        && !rest.trim_start().starts_with(['.', '(', '['])
}

/// Whether a pattern's own keys bind `member` under its own name (fork `destructuredKeys`, name-matcher.ts:31492-31499,
/// read for one name): each comma-separated part is `key` or `key: name`, a default `= …` dropped from each side;
/// the last part naming `member` decides, and binds it as its own key only when that key is `member`.
fn binds_own_key(pattern: &str, member: &str) -> bool {
    let mut key_of_member = None;
    for part in pattern.split(',') {
        let mut sides = part.split(':').map(|side| {
            let side = side.trim();
            side.find('=')
                .filter(|&at| !side[at..].contains('\n'))
                .map_or(side, |at| side[..at].trim_end())
        });
        let key = sides.next().unwrap_or("");
        let name = sides.next().unwrap_or(key);
        if is_plain_identifier(key) && name == member {
            key_of_member = Some(key);
        }
    }
    key_of_member == Some(member)
}

/// Whether `file_path` binds `member` by destructuring it off the object at `path` (fork `destructuresMember`,
/// name-matcher.ts:15894-15910): `{ load }` or `{ a, load = fallback }` off `App`, not `{ x: load }`, which binds
/// `load` to `App.x`. The pattern's path is read with its whitespace dropped. The file is read with comments and
/// string contents blanked, and only when its raw text holds a `}` then `=`. The fork keeps each file's patterns in
/// its per-file scan; this reads the file on every call.
pub(crate) fn destructures_member(file_path: &str, path: &str, member: &str, ctx: &dyn ResolutionContext) -> bool {
    let Some(source) = ctx.read_file(file_path) else {
        return false;
    };
    let Ok(pattern) = DESTRUCTURED_OFF_PATH.as_ref() else {
        return false;
    };
    if !closes_then_assigns(&source) {
        return false;
    }
    let code = blank_string_contents(&strip_comments_for_regex(&source, CommentLang::TypeScript), None);
    pattern.captures_iter(&code).any(|m| {
        let (Some(whole), Some(keys), Some(at)) = (m.get(0), m.get(1), m.get(2)) else {
            return false;
        };
        off_whole_path(&code[whole.end()..])
            && at.as_str().split_whitespace().collect::<String>() == path
            && binds_own_key(keys.as_str(), member)
    })
}
