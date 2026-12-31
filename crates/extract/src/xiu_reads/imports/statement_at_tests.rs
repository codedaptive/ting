// codechi:test zit
//! Tests for `statement_at`.

use super::statement_at::statement_at;
use super::ImportStatement;
use crate::xiu_reads::xiu_tree::xiu_tree;
use ::shared::Language;

#[test]
fn statement_at_takes_line_and_text_from_the_node() {
    let rows = [
        ("first line", "use a;", 1, "use a;"),
        (
            "after an attribute",
            "#[cfg(test)]\npub use b;\n",
            2,
            "pub use b;",
        ),
        (
            "across lines",
            "\n\nuse c::{\n    d,\n};\n",
            3,
            "use c::{\n    d,\n};",
        ),
    ];
    for (name, content, line, text) in rows {
        let tree = xiu_tree(content, Language::Rust).expect("rust tree");
        let mut cursor = tree.walk();
        let node = tree
            .root_node()
            .named_children(&mut cursor)
            .find(|n| n.kind() == "use_declaration")
            .expect("use node");
        let expected = ImportStatement {
            line,
            text: text.to_owned(),
            names: vec!["n".to_owned()],
            from: Some("f".to_owned()),
        };
        assert_eq!(
            statement_at(node, content, Some("f".to_owned()), vec!["n".to_owned()]),
            expected,
            "{name}"
        );
    }
}
