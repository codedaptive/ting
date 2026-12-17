//! `is_bare_python_call`: whether a Python call is written as a bare name.

use resolve_name_memo::ExactNameMemo;
use resolve_name_memo::ref_line;
use resolve_base_model::context::ResolutionContext;
use resolve_base_python_text::is_python_word_char;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// Whether `r` is a Python `calls` reference to a plain name (`^[A-Za-z_]\w*$`, ASCII) whose line, from `r`'s column,
/// reads the name then `(` (whitespace between allowed): the fork's `bare` call shape (`pythonCallShape`,
/// `name-matcher.ts:4644-4651`), `get(1)`, which cannot mean a method as Python has no implicit `self`. The line is
/// read through `memo`; false for a line the file lacks.
///
/// Only the bare shape is ported. A call through a receiver chain (`a.b.name(`, the fork's `chained` shape,
/// `4652-4657` and `4671-4683`) and `self.name(` / `cls.name(` get no Python filter here.
pub(crate) fn is_bare_python_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    let name = r.reference_name.as_str();
    if r.language != Language::Python
        || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
        || !name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        || !name.chars().all(is_python_word_char)
    {
        return false;
    }
    let Some((line, column)) = ref_line(r, ctx, memo) else {
        return false;
    };
    line[column..].strip_prefix(name).is_some_and(|rest| rest.trim_start().starts_with('('))
}
