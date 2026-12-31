// codechi:test zit
// Fork 4fdda779 languages/python.ts:63-75: isAsync and isStatic read the definition's preceding sibling.
use super::parse_python_tests::{first_of_kind, parse};
use super::PythonExtractor;
use crate::tree_sitter::{MetadataHooks, WalkSource};

#[test]
fn zut_is_async_reads_the_previous_sibling() {
    // The grammar puts `async` inside the function_definition, so the fork's sibling check never sees it.
    for source in ["def f():\n    pass\n", "async def f():\n    pass\n", "@deco\ndef f():\n    pass\n"] {
        let tree = parse(source);
        assert_eq!(PythonExtractor.is_async(first_of_kind(tree.root_node(), "function_definition")), Some(false), "{source:?}");
    }
}

#[test]
fn zut_is_static_reads_a_staticmethod_decorator() {
    for (source, expected) in [
        ("class C:\n    @staticmethod\n    def f():\n        pass\n", true),
        ("@functools.staticmethod\ndef f():\n    pass\n", true),
        ("class C:\n    @classmethod\n    def f(cls):\n        pass\n", false),
        ("def f():\n    pass\n", false),
    ] {
        let tree = parse(source);
        let node = first_of_kind(tree.root_node(), "function_definition");
        assert_eq!(PythonExtractor.is_static_in(node, &WalkSource::utf8(source)), Some(expected), "{source:?}");
    }
}
