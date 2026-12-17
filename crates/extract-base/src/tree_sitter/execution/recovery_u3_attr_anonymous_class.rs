// codechi:test rit
//! Test-only anonymous-class controls on native grammars (recovery U3): which constructions open an anonymous class
//! and how its supertype is named. Pin: f2b04c92 src/extraction/tree-sitter.ts findAnonymousClassBody 6977-6986 and
//! extractAnonymousClass 6999-7042.

use super::native_fixture::Native;
use super::observe::extract_checked;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn class_names(result: &ExtractionResult) -> Vec<&str> {
    let mut names: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Class)
        .map(|n| n.name.as_str())
        .collect();
    names.sort();
    names
}

// Pinned (findAnonymousClassBody 6978-6985): a C# object initializer is an `initializer_expression`, neither
// `class_body` nor `declaration_list`, so `new Widget { X = 1 }` opens no anonymous class.
#[test]
fn guard_recovery_u3_csharp_object_initializer_opens_no_anonymous_class() {
    let native = Native {
        classes: &["class_declaration"],
        methods: &["method_declaration"],
        ..Native::new("csharp", Language::Csharp)
    };
    let source = "class C {\n  void M() { var w = new Widget { X = 1 }; }\n}";
    let result = extract_checked("src/C.cs", source, &native);
    assert_eq!(class_names(&result), ["C"]);
}

// Pinned (extractAnonymousClass 7010-7015 and 7026-7031): generic arguments are cut at the first `<` before the
// qualifier split, so a qualified type argument cannot rename the supertype. The extends ref is `Base` at the type
// node's zero-based row and column.
#[test]
fn guard_recovery_u3_java_anonymous_supertype_cuts_generics_before_the_qualifier() {
    let native = Native {
        classes: &["class_declaration"],
        methods: &["method_declaration"],
        calls: &["method_invocation"],
        ..Native::new("java", Language::Java)
    };
    let source = "class C { void n() { Object o = new Base<pkg.Item>() { public void go() {} }; } }";
    let result = extract_checked("src/C.java", source, &native);
    assert_eq!(class_names(&result), ["<Base$anon@1>", "C"]);
    let anon: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.name == "<Base$anon@1>")
        .map(|n| n.id.as_str())
        .collect();
    let extends: Vec<(&str, u32, u32)> = result
        .unresolved_references
        .iter()
        .filter(|r| {
            anon.contains(&r.from_node_id.as_str())
                && r.reference_kind == ReferenceKind::Edge(EdgeKind::Extends)
        })
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect();
    assert_eq!(extends, [("Base", 0, 36)]);
}
