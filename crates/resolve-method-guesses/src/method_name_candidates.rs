//! `method_name_candidates`: the methods a by-name guess for a member call chooses among.

use resolve_class_calls::is_react_lifecycle_method;
use resolve_class_calls::is_vue_component_method;
use resolve_receiver_words::owner_name;
use resolve_rank::AMBIGUOUS_NAME_CEILING;
use resolve_class_calls::ClassSearch;
use resolve_call_syntax::is_js_family;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_files::is_test_path;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// HTTP and CRUD action names a framework dispatches to a view or controller (fork `DISPATCHED_ACTIONS`).
const DISPATCHED_ACTIONS: [&str; 17] = [
    "get",
    "post",
    "put",
    "patch",
    "delete",
    "head",
    "options",
    "index",
    "show",
    "store",
    "update",
    "destroy",
    "create",
    "edit",
    "list",
    "retrieve",
    "partial_update",
];

/// Owners whose actions a framework calls (fork `DISPATCHED_OWNER`, `/(?:View|ViewSet|APIView|Controller|Endpoint|ViewMixin)$/`).
fn is_dispatched_owner(owner: &str) -> bool {
    [
        "View",
        "ViewSet",
        "APIView",
        "Controller",
        "Endpoint",
        "ViewMixin",
    ]
    .iter()
    .any(|s| owner.ends_with(s))
}

/// The methods named `method` a by-name guess may take, and how they were narrowed (fork `matchMethodCall` strategy
/// 3's filters, name-matcher.ts:25314-25401): every method of the name, for a Kotlin call none the calling file cannot
/// see (`is_kotlin_extension_in_scope`, :25329-25335, as if no method had the name there, so not `narrowed`), of the
/// reference's language when there is one; for a C# receiver that is a local of a built-in type
/// (`is_csharp_built_in_receiver`), only extension methods (`is_csharp_extension_method`, :25340); for a JS-family
/// receiver the file imports (`is_import_binding`), none in the calling file, since the receiver is another module's
/// value (`narrowed` when one went, :25341-25352); none that is a framework view's dispatched action or, for a Kotlin
/// call, a bitwise infix on a number type (`is_kotlin_number_bitwise`, :25354-25360; `narrowed`); none of another
/// library's unnamed Dart extension (`is_foreign_unnamed_dart_extension_member`, `narrowed`, :25361-25366); none of a
/// test suite's from production code; only those lexically reachable (`scoped_out` when one went); then none of the
/// JS family's framework-called methods (`js_component_methods`, `narrowed`). `None` above the ambiguous-name ceiling
/// (#999), where no receiver-word score picks reliably. The fork's exception for a Kotlin object expression's member
/// out of reach, which leaves `scoped_out` unset (:25380-25383), is not ported. The Kotlin, C# and Dart filters read
/// their files through the resolver's `exact`.
pub(crate) fn method_name_candidates(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    search: &ClassSearch<'_>,
    languages: &[&dyn resolve_language_api::LanguageResolver],
    resolver: &dyn resolve_language_api::LanguageResolver,
) -> Option<(Vec<Node>, bool, bool)> {
    let named = ctx.get_nodes_by_name(method);
    if named.len() > AMBIGUOUS_NAME_CEILING {
        return None;
    }
    let methods: Vec<Node> = named
        .into_iter()
        .filter(|n| n.kind == NodeKind::Method && n.name == method)
        .filter(|n| resolver.in_scope(n, r, ctx))
        .collect();
    let same_language: Vec<Node> = methods
        .iter()
        .filter(|m| m.language == r.language)
        .cloned()
        .collect();
    let mut targets = if same_language.is_empty() {
        methods
    } else {
        same_language
    };
    resolver.restrict(&mut targets, receiver, r, ctx);
    let js = is_js_family(r.language);
    let mut narrowed = js
        && resolver.binds(receiver, r, ctx)
        && drops(&mut targets, |m| m.file_path != r.file_path);
    narrowed |= drops(&mut targets, |m| {
        !(DISPATCHED_ACTIONS.contains(&m.name.as_str())
            && is_dispatched_owner(owner_name(m).unwrap_or("")))
            && !resolver.primitive(m, r)
    });
    if targets.iter().any(|m| m.language == Language::Dart && m.kind == NodeKind::Method) {
        narrowed |= drops(&mut targets, |m| {
            languages.iter().find(|l| l.languages().contains(&m.language))
                .is_none_or(|rule| rule.exported(m, &r.file_path, ctx))
        });
    }
    if !is_test_path(&r.file_path) {
        targets.retain(|m| !is_test_path(&m.file_path));
    }
    let scoped_out = drops(&mut targets, |m| (search.visible)(m));
    narrowed |= js && js_component_methods(&mut targets, receiver, r, ctx);
    Some((targets, narrowed, scoped_out))
}

/// Keeps the targets `keep` accepts; true when any went.
fn drops(targets: &mut Vec<Node>, keep: impl Fn(&Node) -> bool) -> bool {
    let before = targets.len();
    targets.retain(|m| keep(m));
    targets.len() != before
}

/// Drops the methods a JS framework calls itself, true when any went: a Vue component's own method unless the call is
/// `this.m()` in its file (`is_vue_component_method`, :25385-25392), and, for a receiver other than `this` or `super`,
/// a React class component's lifecycle method (`is_react_lifecycle_method`, :25394-25400).
fn js_component_methods(
    targets: &mut Vec<Node>,
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    let vue = drops(targets, |m| {
        !is_vue_component_method(m) || (receiver == "this" && m.file_path == r.file_path)
    });
    let react = !matches!(receiver, "this" | "super")
        && drops(targets, |m| !is_react_lifecycle_method(m, ctx));
    vue || react
}
