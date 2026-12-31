// codechi:test zit
//! Tests for `compact`.

use super::compact::compact;
use crate::xiu_reads::xiu_tree::xiu_tree;
use ::shared::Language;

#[test]
fn compact_drops_whitespace_from_the_node_text() {
    let rows = [
        ("plain", "a::b", "a::b"),
        ("spaced", "a :: b", "a::b"),
        ("broken over lines", "a\n    ::\tb", "a::b"),
    ];
    for (name, path, expected) in rows {
        let content = format!("use {path};");
        let tree = xiu_tree(&content, Language::Rust).expect("rust tree");
        let clause = tree
            .root_node()
            .child(0)
            .and_then(|use_| use_.child_by_field_name("argument"))
            .expect("use clause");
        assert_eq!(compact(clause, &content), expected, "{name}");
    }
}
