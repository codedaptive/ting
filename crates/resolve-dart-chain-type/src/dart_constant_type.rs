//! `dart_constant_type`: the type a Dart constant holds.

use resolve_dart_locals::dart_code_of;
use resolve_dart_chain_text::dart_simple_type_name;
use crate::dart_initializer_type::dart_initializer_type;
use crate::dart_non_type_words::DART_NON_TYPE_WORDS;
use resolve_syntax::cached_bytes_regex;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// How far from its first line a constant's declaration is looked for, in bytes (the fork's 600 UTF-16 units, the
/// same on ASCII): room for the annotations and modifiers before it.
const REACH: usize = 600;

/// The type the Dart constant is declared with, `static const Foo x = …` or `final Foo? x = …`, as a simple name; with
/// none written, what its initializer evaluates to, riverpod's `static const autoDispose =
/// AutoDisposeFutureProviderBuilder();` (fork `dartConstantType`, `name-matcher.ts:6112-6122`). The initializer is
/// typed one level deeper, as if called from the constant's first line. `None` when the declaration is not found.
pub(crate) fn dart_constant_type(
    constant: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<String> {
    let code = dart_code_of(&constant.file_path, ctx, memo)?;
    let from = *code.line_starts.get(usize::try_from(constant.start_line).ok()?.checked_sub(1)?)?;
    let window = &code.text.as_bytes()[from..code.text.len().min(from + REACH)];
    // The fork's `\w` is ASCII; its `=(?![=>])` is the `=` with the byte after it checked here.
    let pattern = format!(
        r"(?-u:\b)(?:const|final|var)\s+(?:([A-Za-z_$][0-9A-Za-z_$.]*)\s*(?:<(?-u:[^;=])*>)?\s*\??\s+)?{}\s*=",
        regex::escape(&constant.name)
    );
    let head = cached_bytes_regex(&pattern)?
        .captures_iter(window)
        .find(|c| c.get(0).is_some_and(|m| !matches!(window.get(m.end()), Some(b'=' | b'>'))))?;
    if let Some(written) = head.get(1).map(|m| String::from_utf8_lossy(m.as_bytes()).into_owned()) {
        if !DART_NON_TYPE_WORDS.contains(&written.as_str()) {
            return dart_simple_type_name(&written);
        }
    }
    let site = UnresolvedRef { file_path: constant.file_path.clone(), line: constant.start_line, column: 0, ..r.clone() };
    let init = from + head.get(0)?.end();
    dart_initializer_type(&code.text, init, &site, ctx, memo, depth + 1)
}
