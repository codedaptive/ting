// codechi:test zit
//! Tests for `use_names`.

use super::use_names::use_names;
use crate::xiu_reads::xiu_tree::xiu_tree;
use ::shared::Language;

#[test]
fn use_names_flattens_a_clause_into_full_paths() {
    let rows: [(&str, &str, &[&str]); 6] = [
        ("path", "a :: b", &["a::b"]),
        ("alias", "a::b  as  c", &["a::b as c"]),
        ("glob", "a::b::*", &["a::b::*"]),
        (
            "nested groups",
            "a::{b::C, d::{E, F as G}, self}",
            &["a::b::C", "a::d::E", "a::d::F as G", "a::self"],
        ),
        ("root group", "{x, y::z}", &["x", "y::z"]),
        (
            "comment in group",
            "a::{b, /* note */ c}",
            &["a::b", "a::c"],
        ),
    ];
    for (name, clause, expected) in rows {
        let content = format!("use {clause};");
        let tree = xiu_tree(&content, Language::Rust).expect("rust tree");
        let node = tree
            .root_node()
            .child(0)
            .and_then(|use_| use_.child_by_field_name("argument"))
            .expect("use clause");
        assert_eq!(use_names(node, &content), expected, "{name}");
    }
}
