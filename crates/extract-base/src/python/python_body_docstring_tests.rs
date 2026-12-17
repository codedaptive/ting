// codechi:test zit
// Fork 4fdda779 languages/python.ts:29-52: getBodyDocstring.
use super::parse_python_tests::{first_of_kind, parse};
use super::python_body_docstring::python_body_docstring;
use crate::tree_sitter::WalkSource;

#[test]
fn zut_body_docstring_is_the_leading_string_literal() {
    for (source, kind, expected) in [
        ("\"\"\"Module guide.\"\"\"\nx = 1\n", "module", Some("Module guide.")),
        ("# head\n'''Module.'''\n", "module", Some("Module.")),
        ("def f():\n    # note\n    \"\"\"Doc.\n\n    More.\n    \"\"\"\n", "function_definition", Some("Doc.\n\nMore.")),
        ("class C:\n    r'''Raw \\d.'''\n", "class_definition", Some("Raw \\d.")),
        ("def f():\n    (\"a\" \"b\")\n", "function_definition", Some("ab")),
        ("def f():\n    u\"Uni.\"\n", "function_definition", Some("Uni.")),
        ("def f():\n    b\"x\"\n", "function_definition", None),
        ("def f():\n    \"a\" f\"b\"\n", "function_definition", None),
        ("def f():\n    \"a\",\n", "function_definition", None),
        ("def f():\n    x = 1\n    \"\"\"late\"\"\"\n", "function_definition", None),
        ("def f():\n    \"\"\"   \"\"\"\n", "function_definition", None),
        ("x = 1\n", "module", None),
    ] {
        let tree = parse(source);
        let node = first_of_kind(tree.root_node(), kind);
        assert_eq!(python_body_docstring(node, &WalkSource::utf8(source)).as_deref(), expected, "{source:?}");
    }
}
