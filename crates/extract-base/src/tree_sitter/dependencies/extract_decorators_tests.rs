// codechi:test rit
use super::{
    super::{extract_tree_sitter, test_support::named},
    test_support::Config,
};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
// Pinned (f2b04c92 tree-sitter.ts:7103-7109 and 7153-7164; kernel/src/csharp.rs:708-710): only `modifiers` is
// descended and `attribute_list` is not an accepted kind, so a C# attribute decorates nothing, with or without a
// comment before the method.
#[test]
fn recovery_u3_csharp_attribute_list_across_a_comment_decorates_nothing() {
    let result = extract_tree_sitter(
        "test.cs",
        "class C {\n [MyAttr]\n // note\n void M() {}\n}",
        &Config {
            language: Language::Csharp,
            functions: &[],
            methods: &["method_declaration"],
            classes: &["class_declaration"],
            calls: &[],
            hooks: Box::new(()),
            options: Default::default,
        },
    );
    let refs: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Decorates))
        .collect();
    assert_eq!(named(&result, "M").kind, NodeKind::Method);
    let names: Vec<&str> = refs.iter().map(|r| r.reference_name.as_str()).collect();
    assert_eq!(names, Vec::<&str>::new());
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
#[path = "../execution/recovery_u3_attr_anonymous_class.rs"]
mod recovery_u3_attr_anonymous_class;
#[path = "../execution/recovery_u3_attr_body_bound_names.rs"]
mod recovery_u3_attr_body_bound_names;
#[path = "../execution/recovery_u3_attr_commonjs_exports.rs"]
mod recovery_u3_attr_commonjs_exports;
#[path = "../execution/recovery_u3_attr_cpp_fn_ptr.rs"]
mod recovery_u3_attr_cpp_fn_ptr;
#[path = "../execution/recovery_u3_attr_decorator_siblings.rs"]
mod recovery_u3_attr_decorator_siblings;
#[path = "../execution/recovery_u3_attr_decorator_targets.rs"]
mod recovery_u3_attr_decorator_targets;
#[path = "../execution/recovery_u3_attr_route_macros.rs"]
mod recovery_u3_attr_route_macros;
#[path = "../execution/recovery_u3_attr_tauri_command.rs"]
mod recovery_u3_attr_tauri_command;
