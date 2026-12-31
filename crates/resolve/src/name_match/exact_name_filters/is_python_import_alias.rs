use super::super::ExactNameMemo;
use super::ref_line::ref_line;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, ReferenceKind};

pub(crate) fn is_python_import_alias(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    if r.language != Language::Python || r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports) {
        return false;
    }
    let Some((line, column)) = ref_line(r, ctx, memo) else {
        return false;
    };
    let (before, token) = line.split_at(column);
    token.starts_with(r.reference_name.as_str())
        && before.trim_end().strip_suffix("as").is_some_and(|prefix| prefix.ends_with(char::is_whitespace))
}
