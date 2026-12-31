// codechi:test rit
//! A standard-library method name on an untyped Swift receiver, kept for the project's extension of an outside type.
//! Expected values from fork name-matcher.ts:7598-7623.

use super::is_swift_std_name_kept::is_swift_std_name_kept;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

const EXTENSION: &str = "extension Array {\nfunc sorted(limit: Int) -> [Element] { [] }\n}\n";

/// `Decl.swift` holds `decl` with the owner `Array` (kind `kind`) on line 1 and its `sorted` on line 2; `Use.swift`
/// holds `call` on line 2, the reference at its column 0.
fn fixture(decl: &str, kind: NodeKind, call: &str, language: Language) -> (MemoryContext, Node, UnresolvedRef) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Decl.swift", decl);
    ctx.add_file("Use.swift", &format!("func run() {{\n{call}\n}}\n"));
    let mut owner = node("owner", kind, "Array", "Array", "Decl.swift", Language::Swift, 1);
    owner.end_line = 3;
    ctx.add_node(owner);
    let target = node("target", NodeKind::Method, "sorted", "Array::sorted", "Decl.swift", language, 2);
    ctx.add_node(target.clone());
    let mut r = uref("caller", "xs.sorted", EdgeKind::Calls.into(), "Use.swift", Language::Swift, 2);
    r.column = 0;
    (ctx, target, r)
}

#[test]
fn zut_an_extended_outside_type_with_fitting_labels_is_kept() {
    let (ctx, target, r) = fixture(EXTENSION, NodeKind::Class, "xs.sorted(limit: 1)", Language::Swift);
    assert!(is_swift_std_name_kept(&target, &r, &ctx));
}

#[test]
fn zut_member_access_uses_js_whitespace() {
    let cases = [
        ("U+FEFF is whitespace", "xs.\u{FEFF}sorted(limit: 1)", true),
        ("U+0085 is not whitespace", "xs.\u{85}sorted(limit: 1)", false),
        ("U+0085 before the paren is not whitespace", "xs.sorted\u{85}(limit: 1)", false),
    ];
    let mut failures = Vec::new();
    for (name, call, expected) in cases {
        let (ctx, target, r) = fixture(EXTENSION, NodeKind::Class, call, Language::Swift);
        let actual = is_swift_std_name_kept(&target, &r, &ctx);
        if actual != expected {
            failures.push((name, expected, actual));
        }
    }
    assert!(failures.is_empty(), "failed rows (name, expected, actual): {failures:?}");
}

#[test]
fn zut_a_project_type_of_the_owner_name_keeps_nothing() {
    let decl = "class Array {\nfunc sorted(limit: Int) -> [Int] { [] }\n}\n";
    let (ctx, target, r) = fixture(decl, NodeKind::Class, "xs.sorted(limit: 1)", Language::Swift);
    assert!(!is_swift_std_name_kept(&target, &r, &ctx));
}

#[test]
fn zut_a_call_missing_the_label_keeps_nothing() {
    let (ctx, target, r) = fixture(EXTENSION, NodeKind::Class, "xs.sorted()", Language::Swift);
    assert!(!is_swift_std_name_kept(&target, &r, &ctx));
}

#[test]
fn zut_a_trailing_closure_access_does_not_take_a_later_calls_labels() {
    let (ctx, target, r) = fixture(EXTENSION, NodeKind::Class, "xs.sorted { $0 }.sorted(limit: 1)", Language::Swift);
    assert!(!is_swift_std_name_kept(&target, &r, &ctx));
}

#[test]
fn zut_a_longer_member_name_is_not_the_access() {
    // `.sortedKeys` is passed over; the `.sorted(` after it is the access.
    let (ctx, target, r) = fixture(EXTENSION, NodeKind::Class, "xs.sortedKeys.sorted(limit: 1)", Language::Swift);
    assert!(is_swift_std_name_kept(&target, &r, &ctx));
}

#[test]
fn zut_the_access_is_read_from_the_calls_column() {
    let call = "a.sorted { $0 }; xs.sorted(limit: 1)";
    let (ctx, target, mut r) = fixture(EXTENSION, NodeKind::Class, call, Language::Swift);
    assert!(!is_swift_std_name_kept(&target, &r, &ctx));
    r.column = 17;
    assert!(is_swift_std_name_kept(&target, &r, &ctx));
}

#[test]
fn zut_contract_utf16_column_keeps_the_later_extension_call() {
    let call = "let s = \"漢漢漢漢漢漢漢漢\"; a.sorted { $0 }; xs.sorted(limit: 1)";
    let (ctx, target, mut r) = fixture(EXTENSION, NodeKind::Class, call, Language::Swift);
    r.column = 37;
    assert!(is_swift_std_name_kept(&target, &r, &ctx));
}

#[test]
fn zut_a_member_of_another_language_keeps_nothing() {
    let (ctx, target, r) = fixture(EXTENSION, NodeKind::Class, "xs.sorted(limit: 1)", Language::Kotlin);
    assert!(!is_swift_std_name_kept(&target, &r, &ctx));
}

#[test]
fn zut_a_member_without_an_owner_keeps_nothing() {
    let (ctx, mut target, r) = fixture(EXTENSION, NodeKind::Class, "xs.sorted(limit: 1)", Language::Swift);
    target.qualified_name = "sorted".into();
    assert!(!is_swift_std_name_kept(&target, &r, &ctx));
}
