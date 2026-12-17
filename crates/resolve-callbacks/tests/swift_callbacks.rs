//! Function-as-value references: functions only (methods too outside the bare-function languages), the same file
//! first, unique-or-drop across files.

use ::resolve_base_resolver::JsImportResolver;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{Language, Node, NodeKind, ReferenceKind};
use resolve_callbacks::resolve_function_ref;
use resolve_go_memo::GoMemo;

fn fref(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref(
        "registrar",
        name,
        ReferenceKind::FunctionRef,
        file,
        language,
        7,
    )
}

fn at(
    id: &str,
    kind: NodeKind,
    name: &str,
    qualified: &str,
    file: &str,
    language: Language,
    line: u32,
) -> Node {
    node(id, kind, name, qualified, file, language, line)
}

fn pick(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, f64)> {
    resolve_function_ref(r, &context_of(nodes), &GoMemo::default(), &JsImportResolver::new())
        .map(|m| (m.target_node_id, m.confidence))
}

#[test]
fn swift_scope_contract_enclosing_method_resolves() {
    // Fork name-matcher.ts:1623-1650, :1657-1676: one enclosing method resolves.
    let nodes = vec![
        at("registrar", NodeKind::Method, "wire", "Panel::wire", "a.swift", Language::Swift, 7),
        at("tap", NodeKind::Method, "handleTap", "Panel::handleTap", "a.swift", Language::Swift, 12),
    ];
    assert_eq!(pick(&fref("handleTap", "a.swift", Language::Swift), nodes), Some(("tap".into(), 0.95)));
}

#[test]
fn swift_scope_contract_other_type_method_is_refused() {
    // Fork name-matcher.ts:1623-1650: another type has no implicit self.
    let nodes = vec![
        at("registrar", NodeKind::Method, "wire", "Panel::wire", "a.swift", Language::Swift, 7),
        at("tap", NodeKind::Method, "handleTap", "Other::handleTap", "a.swift", Language::Swift, 12),
    ];
    assert_eq!(pick(&fref("handleTap", "a.swift", Language::Swift), nodes), None);
}

#[test]
fn swift_scope_contract_extension_method_shorter_prefix_resolves() {
    // Fork name-matcher.ts:1640-1646: an extension prefix can be a suffix of the enclosing type.
    let nodes = vec![
        at("registrar", NodeKind::Method, "wire", "Module::Holder::wire", "a.swift", Language::Swift, 7),
        at("method", NodeKind::Method, "m", "Holder::m", "a.swift", Language::Swift, 12),
    ];
    assert_eq!(pick(&fref("m", "a.swift", Language::Swift), nodes), Some(("method".into(), 0.95)));
}

#[test]
fn swift_scope_contract_enclosing_method_overloads_are_refused() {
    // Fork name-matcher.ts:1657-1667: a same-file all-method overload family is ambiguous.
    let nodes = vec![
        at("registrar", NodeKind::Method, "wire", "Session::wire", "a.swift", Language::Swift, 7),
        at("first", NodeKind::Method, "request", "Session::request", "a.swift", Language::Swift, 12),
        at("second", NodeKind::Method, "request", "Session::request", "a.swift", Language::Swift, 20),
    ];
    assert_eq!(pick(&fref("request", "a.swift", Language::Swift), nodes), None);
}
