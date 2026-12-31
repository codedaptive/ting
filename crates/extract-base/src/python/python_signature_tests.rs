// codechi:test zit
// Fork 4fdda779 languages/python.ts:53-62: getSignature.
use super::parse_python_tests::{first_of_kind, parse};
use super::python_signature::python_signature;
use crate::tree_sitter::WalkSource;

#[test]
fn zut_signature_is_parameters_and_return_type() {
    for (source, kind, expected) in [
        ("def f(a, b) -> int:\n    pass\n", "function_definition", Some("(a, b) -> int")),
        ("def f(self, *args, k=1):\n    pass\n", "function_definition", Some("(self, *args, k=1)")),
        ("def f():\n    pass\n", "function_definition", Some("()")),
        ("class C:\n    pass\n", "class_definition", None),
    ] {
        let tree = parse(source);
        let node = first_of_kind(tree.root_node(), kind);
        assert_eq!(python_signature(node, &WalkSource::utf8(source)).as_deref(), expected, "{source:?}");
    }
}
