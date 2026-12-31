// codechi:test rit
use super::MetadataHooks;
use crate::tree_sitter::WalkSource;

struct LegacyMetadata;
impl MetadataHooks for LegacyMetadata {
    fn visibility(&self, _: ::tree_sitter::Node) -> Option<::shared::Visibility> { Some(::shared::Visibility::Private) }
    fn is_static(&self, _: ::tree_sitter::Node) -> Option<bool> { Some(true) }
    fn is_async(&self, _: ::tree_sitter::Node) -> Option<bool> { Some(true) }
    fn is_const(&self, _: ::tree_sitter::Node) -> bool { true }
    fn is_abstract(&self, _: ::tree_sitter::Node) -> bool { true }
}

fn metadata_tree() -> ::tree_sitter::Tree {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("typescript").expect("typescript grammar")).unwrap();
    parser.parse("class A {}", None).unwrap()
}

#[test]
fn zut_defer_fallback_visibility_in_delegates_to_legacy_hook() {
    let tree = metadata_tree();
    assert_eq!(LegacyMetadata.visibility_in(tree.root_node(), &WalkSource::utf8("class A {}")), Some(::shared::Visibility::Private));
}
#[test]
fn zut_defer_fallback_is_static_in_delegates_to_legacy_hook() {
    let tree = metadata_tree();
    assert_eq!(LegacyMetadata.is_static_in(tree.root_node(), &WalkSource::utf8("class A {}")), Some(true));
}
#[test]
fn zut_defer_fallback_is_async_in_delegates_to_legacy_hook() {
    let tree = metadata_tree();
    assert_eq!(LegacyMetadata.is_async_in(tree.root_node(), &WalkSource::utf8("class A {}")), Some(true));
}
#[test]
fn zut_defer_fallback_is_const_in_delegates_to_legacy_hook() {
    let tree = metadata_tree();
    assert!(LegacyMetadata.is_const_in(tree.root_node(), &WalkSource::utf8("class A {}")));
}
#[test]
fn zut_defer_fallback_is_abstract_in_delegates_to_legacy_hook() {
    let tree = metadata_tree();
    assert!(LegacyMetadata.is_abstract_in(tree.root_node(), &WalkSource::utf8("class A {}")));
}

struct ModifierMetadata;
impl MetadataHooks for ModifierMetadata {
    fn modifiers(&self, _: ::tree_sitter::Node) -> Vec<String> { vec!["expect".into()] }
}

#[test]
fn zut_modifiers_in_delegates_to_the_node_only_hook() {
    let tree = metadata_tree();
    assert_eq!(ModifierMetadata.modifiers_in(tree.root_node(), &WalkSource::utf8("class A {}")), ["expect"]);
}
#[test]
fn zut_modifiers_in_is_empty_without_a_hook() {
    let tree = metadata_tree();
    assert!(().modifiers_in(tree.root_node(), &WalkSource::utf8("class A {}")).is_empty());
}

mod integration {
    use crate::tree_sitter::{
        callable_test_support::CallableFixture, extract_tree_sitter, test_support::*, WalkerOptions,
    };
    use ::shared::EdgeKind;
    use ::shared::ExtractionResult;
    use ::shared::ReferenceKind;

    #[test]
    fn zit_absent_metadata_hooks_leave_function_flags_absent_instead_of_false() {
        let result = run("fn f() {}", &Config::default());
        let f = named(&result, "f");
        assert!(
            f.signature.is_none()
                && f.is_exported.is_none()
                && f.is_async.is_none()
                && f.is_static.is_none()
        );
        assert!(
            f.is_abstract.is_none()
                && f.decorators.is_none()
                && f.return_type.is_none()
                && f.type_parameters.is_none()
        );
    }

    fn decorates_of(result: &ExtractionResult, from: &str) -> Vec<(String, u32, u32)> {
        result
            .unresolved_references
            .iter()
            .filter(|r| {
                r.from_node_id == from && r.reference_kind == ReferenceKind::Edge(EdgeKind::Decorates)
            })
            .map(|r| (r.reference_name.clone(), r.line, r.column))
            .collect()
    }

    #[test]
    fn zit_a_decorator_before_a_member_decorates_it_across_a_comment_only_when_comments_are_stepped_over() {
        let source = "class C {\n    @Dec\n    // note\n    method() {}\n}";
        let plain = extract_tree_sitter(
            "src/test.ts",
            source,
            &CallableFixture {
                classes: &["class_declaration"],
                methods: &["method_definition"],
                ..Default::default()
            },
        );
        assert!(decorates_of(&plain, &named(&plain, "method").id).is_empty());
        let stepped = extract_tree_sitter(
            "src/test.ts",
            source,
            &CallableFixture {
                classes: &["class_declaration"],
                methods: &["method_definition"],
                options: || WalkerOptions {
                    decorator_step_over: &["comment"],
                    ..Default::default()
                },
                ..Default::default()
            },
        );
        assert_eq!(
            decorates_of(&stepped, &named(&stepped, "method").id),
            vec![("Dec".to_string(), 2, 4)]
        );
    }

    fn ordered_refs(result: &ExtractionResult, from: &str) -> Vec<(String, ReferenceKind)> {
        let mut found: Vec<_> = result
            .unresolved_references
            .iter()
            .filter(|r| r.from_node_id == from)
            .map(|r| (r.reference_name.clone(), r.reference_kind))
            .collect();
        found.dedup();
        found
    }

    #[test]
    fn zit_a_method_lists_its_type_refs_before_its_decorator_refs() {
        let result = extract_tree_sitter(
            "src/test.ts",
            "class C {\n    @Dec\n    method(x: Foo) {}\n}",
            &CallableFixture {
                classes: &["class_declaration"],
                methods: &["method_definition"],
                ..Default::default()
            },
        );
        assert_eq!(
            ordered_refs(&result, &named(&result, "method").id),
            vec![
                ("Foo".to_string(), ReferenceKind::Edge(EdgeKind::References)),
                ("Dec".to_string(), ReferenceKind::Edge(EdgeKind::Decorates)),
            ]
        );
    }

    #[test]
    fn zit_a_class_lists_its_inheritance_refs_before_its_decorator_refs() {
        let result = extract_tree_sitter(
            "src/test.ts",
            "@Dec class A extends B {}",
            &CallableFixture {
                classes: &["class_declaration"],
                ..Default::default()
            },
        );
        assert_eq!(
            ordered_refs(&result, &named(&result, "A").id),
            vec![
                ("B".to_string(), ReferenceKind::Edge(EdgeKind::Extends)),
                ("Dec".to_string(), ReferenceKind::Edge(EdgeKind::Decorates)),
            ]
        );
    }
}
