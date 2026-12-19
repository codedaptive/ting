// codechi:test rit
use super::{
    callable_test_support::CallableFixture, extract_tree_sitter, test_support::*, LanguageHooks,
    WalkerOptions,
};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

#[test]
fn configured_aggregate_kinds_and_members_use_semantic_scopes() {
    let result = run("struct S { x: i32 } union U { y: i32 } enum E { A, B } trait I { fn go(); } type Alias = S;", &Config {
        structs: &["struct_item"], unions: &["union_item"], enums: &["enum_item"], members: &["enum_variant"],
        interfaces: &["trait_item"], methods: &["function_signature_item"], fields: &["field_declaration"],
        aliases: &["type_item"], ..Default::default()
    });
    for (name, kind) in [
        ("S", NodeKind::Struct),
        ("U", NodeKind::Union),
        ("E", NodeKind::Enum),
        ("I", NodeKind::Interface),
        ("Alias", NodeKind::TypeAlias),
        ("go", NodeKind::Method),
    ] {
        assert_eq!(named(&result, name).kind, kind);
    }
    assert_eq!(named(&result, "A").qualified_name, "E::A");
    assert_eq!(named(&result, "x").qualified_name, "S::x");
}
#[test]
fn bodiless_aggregates_are_skipped_unless_the_mapping_explicitly_keeps_them() {
    let skipped = run(
        "struct Unit;",
        &Config {
            structs: &["struct_item"],
            ..Default::default()
        },
    );
    assert_eq!(skipped.nodes.len(), 1);
    let kept = run(
        "struct Unit;",
        &Config {
            structs: &["struct_item"],
            options: || WalkerOptions {
                allow_bodiless_struct: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    assert_eq!(named(&kept, "Unit").kind, NodeKind::Struct);
}
struct AliasStruct;
impl LanguageHooks for AliasStruct {
    fn type_alias_kind(&self, _node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        Some(NodeKind::Struct)
    }
}
#[test]
fn aliases_can_be_classified_as_a_struct_by_a_hook() {
    let result = run(
        "type Named = i32;",
        &Config {
            aliases: &["type_item"],
            hooks: Box::new(AliasStruct),
            ..Default::default()
        },
    );
    assert_eq!(named(&result, "Named").kind, NodeKind::Struct);
}

fn heritage_fixture() -> CallableFixture {
    CallableFixture {
        classes: &["class_declaration"],
        interfaces: &["interface_declaration"],
        ..Default::default()
    }
}

fn heritage_refs(result: &ExtractionResult, from: &str, kind: EdgeKind) -> Vec<(String, u32, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == from && r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

#[test]
fn a_class_extends_clause_references_its_superclass_from_the_class() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "class Child extends Parent {}",
        &heritage_fixture(),
    );
    let child = named(&result, "Child");
    assert_eq!(child.kind, NodeKind::Class);
    assert_eq!(
        heritage_refs(&result, &child.id, EdgeKind::Extends),
        vec![("Parent".to_string(), 1, 20)]
    );
}

#[test]
fn an_interface_extends_clause_references_its_base_from_the_interface() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "interface Child extends Parent {}",
        &heritage_fixture(),
    );
    let child = named(&result, "Child");
    assert_eq!(child.kind, NodeKind::Interface);
    assert_eq!(
        heritage_refs(&result, &child.id, EdgeKind::Extends),
        vec![("Parent".to_string(), 1, 24)]
    );
}

#[test]
fn an_implements_clause_lists_each_interface_in_source_order_from_the_class() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "class Multi implements First, Second {}",
        &heritage_fixture(),
    );
    let multi = named(&result, "Multi");
    assert_eq!(
        heritage_refs(&result, &multi.id, EdgeKind::Implements),
        vec![("First".to_string(), 1, 23), ("Second".to_string(), 1, 30)]
    );
}

fn ccpp_member_fixture() -> ExtractionResult {
    let source = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../extract/tests/extract/fixtures/defer_fallback/member_cases.cpp"));
    let native = native_fixture::Native {
        structs: &["struct_specifier"],
        unions: &["union_specifier"],
        enums: &["enum_specifier"],
        ..native_fixture::Native::new("cpp", ::shared::Language::Cpp)
    };
    extract_tree_sitter("member_cases.cpp", source, &native)
}

fn ccpp_member_refs(result: &ExtractionResult, owner: &str) -> Vec<(String, u32, u32)> {
    let node = result.nodes.iter().find(|node| node.name == owner).expect("owner");
    heritage_refs(result, &node.id, EdgeKind::References)
}

#[test]
#[ignore = "reads fixtures from disk"]
fn u3_ccpp_member_declarators_tags_and_templates_reference_their_types() {
    let result = ccpp_member_fixture();
    let refs = ccpp_member_refs(&result, "Holder");
    for expected in [("Foo", 2, 2), ("Foo", 3, 2), ("Foo", 4, 2), ("Bar", 5, 19),
        ("Tag", 6, 9), ("Level", 7, 7), ("Widget", 8, 14), ("Key", 9, 11), ("Value", 9, 32)] {
        assert!(refs.contains(&(expected.0.to_string(), expected.1, expected.2)), "missing {expected:?}: {refs:?}");
    }
}

#[test]
#[ignore = "reads fixtures from disk"]
fn u3_ccpp_member_methods_and_unnamed_aggregates_belong_to_holder() {
    let result = ccpp_member_fixture();
    let refs = ccpp_member_refs(&result, "Holder");
    for expected in [("Return", 13, 2), ("Nested", 14, 9), ("Left", 16, 10), ("Right", 16, 21),
        ("Guarded", 18, 2), ("Otherwise", 20, 2)] {
        assert!(refs.contains(&(expected.0.to_string(), expected.1, expected.2)), "missing {expected:?}: {refs:?}");
    }
    for forbidden in ["Holder", "Param", "Forward", "decltype", "auto"] {
        assert!(!refs.iter().any(|reference| reference.0 == forbidden), "unexpected {forbidden}: {refs:?}");
    }
    assert_eq!(ccpp_member_refs(&result, "Nested"), [("Payload".to_string(), 14, 18)]);
    assert!(ccpp_member_refs(&result, "<anonymous>").is_empty());
}

#[test]
#[ignore = "reads fixtures from disk"]
fn u3_ccpp_member_reference_positions_are_on_type_names() {
    let source = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../extract/tests/extract/fixtures/defer_fallback/member_refs.cpp"));
    let native = native_fixture::Native {
        structs: &["struct_specifier"],
        ..native_fixture::Native::new("cpp", ::shared::Language::Cpp)
    };
    let result = extract_tree_sitter("member_refs.cpp", source, &native);
    assert_eq!(ccpp_member_refs(&result, "a"), [("b".to_string(), 2, 16), ("ns::c".to_string(), 3, 14)]);
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
#[path = "declarations/recovery_u2_structure.rs"]
mod recovery_u2_structure;
#[path = "declarations/recovery_u2_class_expressions.rs"]
mod recovery_u2_class_expressions;
#[path = "declarations/recovery_u2_bodiless.rs"]
mod recovery_u2_bodiless;
#[path = "declarations/recovery_u2_enums.rs"]
mod recovery_u2_enums;
#[path = "declarations/recovery_u2_type_names.rs"]
mod recovery_u2_type_names;
#[path = "declarations/recovery_u2_scopes.rs"]
mod recovery_u2_scopes;
#[path = "declarations/recovery_u2_cpp_brace_scopes.rs"]
mod recovery_u2_cpp_brace_scopes;
#[path = "declarations/recovery_u2_method_sweep_anonymous.rs"]
mod recovery_u2_method_sweep_anonymous;
#[path = "declarations/recovery_u2_method_sweep_callables.rs"]
mod recovery_u2_method_sweep_callables;
#[path = "declarations/recovery_u2_method_sweep_lifecycle.rs"]
mod recovery_u2_method_sweep_lifecycle;
#[path = "declarations/recovery_u2_method_sweep_structures.rs"]
mod recovery_u2_method_sweep_structures;
#[path = "declarations/recovery_u2_method_sweep_wrappers.rs"]
mod recovery_u2_method_sweep_wrappers;
#[path = "declarations/recovery_u2_method_sweep_call_helpers.rs"]
mod recovery_u2_method_sweep_call_helpers;
#[path = "declarations/recovery_u2_method_sweep_closure_names.rs"]
mod recovery_u2_method_sweep_closure_names;
