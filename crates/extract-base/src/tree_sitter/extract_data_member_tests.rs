// codechi:test rit
use super::{extract_tree_sitter, test_support::*, LanguageExtractor};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// Java with its class and field kinds only: a test-only extractor for the fields of one class body.
struct JavaFields;

impl LanguageExtractor for JavaFields {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("java").unwrap()
    }
    fn language(&self) -> Language {
        Language::Java
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["class_declaration"]
    }
    fn field_types(&self) -> &'static [&'static str] {
        &["field_declaration"]
    }
}

#[test]
fn configured_properties_and_fields_have_distinct_kinds_and_static_false_defaults() {
    let source = "struct S { x: i32 }";
    for (kind, config) in [
        (
            NodeKind::Field,
            Config {
                structs: &["struct_item"],
                fields: &["field_declaration"],
                ..Default::default()
            },
        ),
        (
            NodeKind::Property,
            Config {
                structs: &["struct_item"],
                properties: &["field_declaration"],
                ..Default::default()
            },
        ),
    ] {
        let result = run(source, &config);
        let member = named(&result, "x");
        assert_eq!(
            (member.kind, member.is_static, member.is_exported),
            (kind, Some(false), None)
        );
    }
}

#[test]
fn java_field_declarators_take_the_outer_annotation_and_type() {
    let result = extract_tree_sitter("src/C.java", "class C { @Dec Foo a, b; }", &JavaFields);
    for (name, signature) in [("a", "Foo a"), ("b", "Foo b")] {
        let field = named(&result, name);
        assert_eq!(field.kind, NodeKind::Field);
        assert_eq!(field.signature.as_deref(), Some(signature));
        let decorators: Vec<_> = result
            .unresolved_references
            .iter()
            .filter(|r| {
                r.from_node_id == field.id
                    && r.reference_kind == ReferenceKind::Edge(EdgeKind::Decorates)
            })
            .map(|r| (r.reference_name.as_str(), r.line, r.column))
            .collect();
        assert_eq!(decorators, [("Dec", 1, 10)]);
    }
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
#[path = "members_types/recovery_u1_members.rs"]
mod recovery_u1_members;
#[cfg(test)]
#[path = "members_types/recovery_u1_mem_member_bounds.rs"]
mod recovery_u1_mem_member_bounds;
