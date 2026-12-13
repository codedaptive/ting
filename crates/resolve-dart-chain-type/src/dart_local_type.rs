//! `dart_local_type`: the type of the nearest Dart local or parameter a name refers to.

use std::sync::LazyLock;

use regex::bytes::Regex;

use resolve_dart_locals::{dart_code_of, dart_name_uses};
use resolve_dart_chain_text::{dart_group_close, dart_group_open, dart_name_start};
use crate::dart_initializer_type::dart_initializer_type;
use crate::dart_non_type_words::DART_NON_TYPE_WORDS;
use resolve_receiver_patterns::enclosing_scope_start_line;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// How far before a use its declared type is looked for, in bytes (the fork's 120 UTF-16 units, the same on ASCII):
/// room for a type with its arguments. The windows are byte slices, so the patterns read bytes; `\w` is ASCII, as the
/// fork's is.
const BEFORE_REACH: usize = 120;
/// How far before a group's `(` its callee is looked for, in bytes (the fork's 60 UTF-16 units).
const CALLEE_REACH: usize = 60;
/// How far past a group's `)` a closure's arrow or body is looked for, in bytes (the fork's 30 UTF-16 units).
const BODY_REACH: usize = 30;

/// A type, its arguments and `?` before the name (fork `name-matcher.ts:6000`).
static DECLARED: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"([A-Za-z_$][0-9A-Za-z_$]*)\s*(?:<(?-u:[^;{}()=])*>)?\s*\??\s+$").ok());
/// What ends a declaration after its name (fork `:6001-6002`): `=`, `;`, `,`, `)`, `}`, or the `in` of a for-in; never `==`.
static DECLARATION_END: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*(?:[=;,)}]|in(?-u:\b))").ok());
static EQUALITY: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*==").ok());
/// `final x`, `var x`, `late x`, `const x` with no type (fork `:6005`).
static UNTYPED: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?:^|[^0-9A-Za-z_$])(?:final|var|late|const)\s+$").ok());
/// The `=` of an initializer after the name (fork `:6006`); the byte after it is checked apart, for `==` and `=>`.
static ASSIGN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*=").ok());
/// A use listed in a group: followed by `,` or `)`, preceded by `(` or `,` (fork `:6011`).
static LISTED_AFTER: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*[,)]").ok());
static LISTED_BEFORE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"[(,]\s*$").ok());
/// The callee written before a group's `(` (fork `:6014`).
static CALLEE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"([0-9A-Za-z_$]*)\s*(?:<(?-u:[^;{}()])*>)?\s*$").ok());
/// What ends an expression before a `(` that calls it (fork `:6016`).
static CALLED: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"[0-9A-Za-z_$>)\]]\s*$").ok());
/// A closure's arrow or body after its parameters' `)` (fork `:6017`).
static CLOSURE_BODY: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\)\s*(?:async\s*\*?|sync\s*\*)?\s*(?:=>|\{)").ok());

/// The type of the nearest declaration of `name` before the call at `r`, within the function around it (fork
/// `dartLocalType`, `name-matcher.ts:5981-6021`): `Some(Some(type))` for its declared type (`final Ticker _ticker`,
/// `p.Foo? x`, `(BuildContext context)`) or what its initializer evaluates to (`final todo = Todo(…)`); `Some(None)`
/// for a declaration that says no type (an untyped `final x` whose initializer types as nothing, an untyped closure
/// parameter, a `catch (e)`); `None` for no declaration found.
pub(crate) fn dart_local_type(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<Option<String>> {
    let code = dart_code_of(&r.file_path, ctx, memo)?;
    let at = dart_name_start(r, &code)?;
    let line = usize::try_from(enclosing_scope_start_line(r, ctx)).ok()?;
    let start = line.checked_sub(1).and_then(|l| code.line_starts.get(l)).copied().unwrap_or(0);
    let scope = code.text.as_bytes().get(start..at).unwrap_or(&[]);
    let uses = dart_name_uses(&code, &r.file_path, name, memo);
    // The uses before the call, nearest first: uses are in file order.
    let before_call = uses.partition_point(|&u| u < at);
    for &u in uses[..before_call].iter().rev().take_while(|&&u| u >= start) {
        let pos = u - start;
        let before = &scope[pos.saturating_sub(BEFORE_REACH)..pos];
        let after = scope.get(pos + name.len()..).unwrap_or(&[]);
        if let Some(typed) = declared_type(before, after) {
            return Some(Some(typed));
        }
        if UNTYPED.as_ref()?.is_match(before) {
            let init = ASSIGN.as_ref()?.find(after).map(|m| m.end());
            let init = init.filter(|&end| !matches!(after.get(end), Some(b'=' | b'>')));
            return Some(init.and_then(|end| dart_initializer_type(&code.text, u + name.len() + end, r, ctx, memo, depth)));
        }
        let listed = LISTED_AFTER.as_ref()?.is_match(after) && LISTED_BEFORE.as_ref()?.is_match(before);
        if listed && is_untyped_parameter(&code.text, u) {
            return Some(None);
        }
    }
    None
}

/// The type written before a use that declares the name (fork `name-matcher.ts:6000-6002`): a word that is no
/// `DART_NON_TYPE_WORDS` entry, with the use followed by what ends a declaration.
fn declared_type(before: &[u8], after: &[u8]) -> Option<String> {
    let found = DECLARED.as_ref()?.captures(before)?;
    let word = String::from_utf8_lossy(found.get(1)?.as_bytes()).into_owned();
    let ends = DECLARATION_END.as_ref()?.is_match(after) && !EQUALITY.as_ref()?.is_match(after);
    (ends && !DART_NON_TYPE_WORDS.contains(&word.as_str())).then_some(word)
}

/// Whether the use at byte `u`, listed in a group, is a closure's untyped parameter (`(context, state) =>`) or a
/// `catch (e)` (fork `name-matcher.ts:6012-6017`); not an argument of a call, `foo(x, (a) {…})`, nor an `if (x) {`.
fn is_untyped_parameter(code: &str, u: usize) -> bool {
    let Some(open) = dart_group_open(code, u) else {
        return false;
    };
    let text = code.as_bytes();
    let lead = &text[open.saturating_sub(CALLEE_REACH)..open];
    let callee = CALLEE.as_ref().and_then(|re| re.captures(lead)).and_then(|c| c.get(1)).map(|m| m.as_bytes());
    if callee == Some(b"catch".as_slice()) {
        return true;
    }
    let Some(close) = dart_group_close(code, open) else {
        return false;
    };
    let tail = &text[close..text.len().min(close + BODY_REACH)];
    !CALLED.as_ref().is_some_and(|re| re.is_match(lead)) && CLOSURE_BODY.as_ref().is_some_and(|re| re.is_match(tail))
}
