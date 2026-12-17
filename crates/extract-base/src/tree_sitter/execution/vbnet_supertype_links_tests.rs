// codechi:test zit
use super::super::vbnet_test_support::{first_of_kind, with_vbnet_tree};
use super::vbnet_supertype_links;
use ::shared::EdgeKind;
use crate::tree_sitter::WalkSource;

const SOURCE: &str =
    "Class C\n    Inherits API.Base.UserDataBase\n    Implements IFoo, IBar(Of T), Global.X.Y\nEnd Class\n";

fn links(kind: &str) -> Vec<(String, EdgeKind, usize, usize)> {
    let mut out = Vec::new();
    with_vbnet_tree(SOURCE, |root| {
        let statement = first_of_kind(root, kind).unwrap();
        out = vbnet_supertype_links(statement, &WalkSource::utf8(SOURCE))
            .into_iter()
            .map(|(name, kind, at)| (name, kind, at.start_position().row + 1, at.start_position().column))
            .collect();
    });
    out
}

#[test]
fn zut_inherits_names_the_last_segment_as_extends() {
    assert_eq!(links("inherits_statement"), [("UserDataBase".to_string(), EdgeKind::Extends, 2, 13)]);
}

#[test]
fn zut_implements_drops_generic_arguments_and_qualifiers() {
    assert_eq!(
        links("implements_statement"),
        [
            ("IFoo".to_string(), EdgeKind::Implements, 3, 15),
            ("IBar".to_string(), EdgeKind::Implements, 3, 21),
            ("Y".to_string(), EdgeKind::Implements, 3, 33),
        ]
    );
}

#[test]
fn zut_other_children_name_no_supertype() {
    assert!(links("identifier").is_empty());
}
