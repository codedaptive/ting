// codechi:test zit
//! Tests for `rust_import`.

use super::rust_import::rust_import;
use crate::xiu_reads::xiu_tree::xiu_tree;
use ::shared::Language;

#[test]
fn rust_import_splits_from_and_names() {
    let rows: [(&str, &str, &str, &[&str]); 6] = [
        ("bare", "use regex;", "", &["regex"]),
        ("path", "use std::fmt::Display;", "std::fmt", &["Display"]),
        (
            "alias with prefix",
            "use a::b::c as d;",
            "a::b",
            &["c as d"],
        ),
        ("glob", "use a::b::*;", "a::b", &["*"]),
        ("group", "use a::{b, c::d};", "a", &["b", "c::d"]),
        (
            "extern alias",
            "pub extern crate foo as bar;",
            "",
            &["foo as bar"],
        ),
    ];
    for (name, content, from, names) in rows {
        let tree = xiu_tree(content, Language::Rust).expect("rust tree");
        let node = tree.root_node().child(0).expect("declaration");
        let statement = rust_import(node, content);
        assert_eq!(statement.from.as_deref(), Some(from), "{name}");
        assert_eq!(statement.names, names, "{name}");
    }
}
