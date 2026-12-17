//! `gate_type_parameter`: a name a declaration declares as a type parameter is that parameter.

use super::declared_type_parameters::declared_type_parameters;
use super::enclosing_declarations::enclosing_declarations;
use super::type_parameter_memo::TypeParameterMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::ReferenceKind;

/// Languages whose declarations carry type parameters.
const GENERIC_LANGUAGES: [Language; 13] = [
    Language::Scala,
    Language::Java,
    Language::Kotlin,
    Language::Csharp,
    Language::Typescript,
    Language::Tsx,
    Language::Swift,
    Language::Rust,
    Language::Dart,
    Language::Go,
    Language::Cpp,
    Language::Vbnet,
    Language::Arkts,
];

/// Where a reference names a type.
const TYPE_REF_KINDS: [EdgeKind; 4] = [
    EdgeKind::References,
    EdgeKind::TypeOf,
    EdgeKind::Returns,
    EdgeKind::Instantiates,
];

/// A capitalised bare name: a type parameter is one (`T`, `Element`).
fn is_type_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_uppercase())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The resolved reference, or `None` when a declaration around the reference declares its name as a type parameter
/// (`class Foo<T>`, `fn f<T: Display>`, `func F[T any]`, `<T extends X> T max()`): that name is the parameter, never a
/// project symbol that shares it. Applied at `resolve_one`'s seam, so every strategy's result obeys it. Only a type
/// reference to a capitalised name in a generic language is gated.
///
/// The fork's Scala value-parameter and member-scope gates come with resolve-jvm. Its C++ gate on a name qualified by
/// a template parameter is not ported: the C/C++ declared-type route (`resolve/src/cpp`) reads template heads itself
/// and refuses a name whose first segment is one.
pub fn gate_type_parameter(
    resolved: Option<ResolvedRef>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &TypeParameterMemo,
) -> Option<ResolvedRef> {
    let found = resolved?;
    let names_a_type =
        matches!(r.reference_kind, ReferenceKind::Edge(k) if TYPE_REF_KINDS.contains(&k));
    if !GENERIC_LANGUAGES.contains(&r.language) || !names_a_type || !is_type_name(&r.reference_name)
    {
        return Some(found);
    }
    let declared = enclosing_declarations(&r.file_path, r.line, ctx)
        .iter()
        .any(|d| declared_type_parameters(d, ctx, memo).contains_key(&r.reference_name));
    (!declared).then_some(found)
}
