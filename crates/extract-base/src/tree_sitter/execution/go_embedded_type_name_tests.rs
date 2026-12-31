// codechi:test zit
//! `go_embedded_type_name` on native Go embeddings (f2b04c92 languages/go.ts:41-67).

use super::go_embedded_type_name::go_embedded_type_name;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// The embedded name of each field of the struct in `source`, in field order.
fn embedded(source: &str) -> Vec<Option<String>> {
    let mut names = Vec::new();
    with_syntax("go", source, |root| {
        let list = find(root, "field_declaration_list").expect("fields");
        let mut cursor = list.walk();
        let fields: Vec<Node> = list.named_children(&mut cursor).filter(|f| f.kind() == "field_declaration").collect();
        names = fields
            .into_iter()
            .map(|f| go_embedded_type_name(f.child_by_field_name("type"), &WalkSource::utf8(source)).map(|n| source[n.byte_range()].to_string()))
            .collect();
    });
    names
}

// Pinned (languages/go.ts:61-66): `Base`, `*Base`, `pkg.Base` and `Base[T]` all embed the name node `Base`.
#[test]
fn every_embedding_form_names_its_type() {
    let source = "package p\ntype S struct {\n\tBase\n\t*Ptr\n\tpkg.Remote\n\tGen[int]\n}\n";
    let names = embedded(source);
    assert_eq!(names, [Some("Base"), Some("Ptr"), Some("Remote"), Some("Gen")].map(|n| n.map(String::from)));
}

// Pinned (languages/go.ts:46-50, 66): a predeclared type embeds nothing, except `error`.
#[test]
fn predeclared_types_embed_nothing_but_error() {
    let names = embedded("package p\ntype S struct {\n\tint\n\terror\n}\n");
    assert_eq!(names, [None, Some("error".to_string())]);
}

// Pinned (languages/go.ts:62-64): an absent type names nothing.
#[test]
fn absent_type_names_nothing() {
    assert!(go_embedded_type_name(None, &WalkSource::utf8("")).is_none());
}
