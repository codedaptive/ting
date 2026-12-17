// codechi:test zit
//! Tests for `python_import`.

use super::python_import::python_import;
use crate::xiu_reads::xiu_tree::xiu_tree;
use ::shared::Language;

#[test]
fn python_import_splits_from_and_names() {
    let rows: [(&str, &str, Option<&str>, &[&str]); 5] = [
        (
            "import",
            "import os.path, sys as s",
            None,
            &["os.path", "sys as s"],
        ),
        (
            "from",
            "from pkg.mod import a, b  as  c",
            Some("pkg.mod"),
            &["a", "b as c"],
        ),
        ("relative", "from ... import x", Some("..."), &["x"]),
        ("wildcard", "from m import *", Some("m"), &["*"]),
        (
            "future",
            "from __future__ import (division,)",
            Some("__future__"),
            &["division"],
        ),
    ];
    for (name, content, from, names) in rows {
        let tree = xiu_tree(content, Language::Python).expect("python tree");
        let node = tree.root_node().child(0).expect("statement");
        let statement = python_import(node, content);
        assert_eq!(statement.from.as_deref(), from, "{name}");
        assert_eq!(statement.names, names, "{name}");
    }
}
