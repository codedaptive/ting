//! `is_bare_php_call`: whether a PHP call is a function call, written with no receiver.

use resolve_name_memo::ExactNameMemo;
use resolve_call_syntax::opens_call;
use resolve_name_memo::ref_line;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// Whether `r` is a PHP `calls` reference to a plain name (`^\w+$`) written bare at its column (fork `isBarePhpCall`,
/// `name-matcher.ts:4522-4537`): `redirect($url)`, `\view('x')`, not `$this->redirect()` or `Foo::view()`. PHP has no
/// implicit `$this`, so such a call can only reach a function. A PHP reference's column is its call expression's, so
/// a call through a receiver sits at the receiver and fails the name test; the `->`/`::` test covers a column that
/// lands on the name. The line is read through `memo`. False for a line the file lacks.
pub(crate) fn is_bare_php_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    let name = r.reference_name.as_str();
    if r.language != Language::Php
        || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
        || name.is_empty()
        || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return false;
    }
    let Some((line, column)) = ref_line(r, ctx, memo) else {
        return false;
    };
    let at = if line[column..].starts_with('\\') { column + 1 } else { column };
    if !line[at..].strip_prefix(name).is_some_and(opens_call) {
        return false;
    }
    let before = line[..at].trim_end();
    !(before.ends_with("->") || before.ends_with("::"))
}
