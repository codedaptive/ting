//! Test-only Python parsing support.

use ::tree_sitter::{Node, Tree};

fn parse(source: &str) -> Tree {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("python").unwrap()).unwrap();
    parser.parse(source, None).unwrap()
}

fn first_of_kind<'a>(node: Node<'a>, kind: &str) -> Node<'a> {
    fn find<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
        if node.kind() == kind {
            return Some(node);
        }
        node.named_children(&mut node.walk()).find_map(|child| find(child, kind))
    }
    find(node, kind).unwrap_or_else(|| panic!("no {kind} node in {}", node.to_sexp()))
}

use extract_base::tree_sitter::{LanguageHooks, MetadataHooks};
use extract_base::tree_sitter::WalkSource;
use extract_base::python::PythonExtractor;
use extract_base::tree_sitter::extract_tree_sitter;
use shared_model::{EdgeKind, ReferenceKind};
#[test]
fn zut_body_docstring_is_the_leading_string_literal() {
    for (source, kind, expected) in [
        ("\"\"\"Module guide.\"\"\"\nx = 1\n", "module", Some("Module guide.")),
        ("# head\n'''Module.'''\n", "module", Some("Module.")),
        (
            "def f():\n    # note\n    \"\"\"Doc.\n\n    More.\n    \"\"\"\n",
            "function_definition",
            Some("Doc.\n\nMore."),
        ),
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
        assert_eq!(
            PythonExtractor.body_docstring(node, &WalkSource::utf8(source)).as_deref(),
            expected,
            "{source:?}"
        );
    }
}
#[test]
fn async_and_static_metadata_follow_siblings_and_decorators() {
    // The grammar puts `async` inside the function_definition, so the fork's sibling check never sees it.
    for source in [
        "def f():\n    pass\n",
        "async def f():\n    pass\n",
        "@deco\ndef f():\n    pass\n",
    ] {
        let tree = parse(source);
        assert_eq!(
            PythonExtractor.is_async(first_of_kind(tree.root_node(), "function_definition")),
            Some(false),
            "{source:?}"
        );
    }

    for (source, expected) in [
        ("class C:\n    @staticmethod\n    def f():\n        pass\n", true),
        ("@functools.staticmethod\ndef f():\n    pass\n", true),
        ("class C:\n    @classmethod\n    def f(cls):\n        pass\n", false),
        ("def f():\n    pass\n", false),
    ] {
        let tree = parse(source);
        let node = first_of_kind(tree.root_node(), "function_definition");
        assert_eq!(
            PythonExtractor.is_static_in(node, &WalkSource::utf8(source)),
            Some(expected),
            "{source:?}"
        );
    }
}

#[test]
fn aliased_from_import_links_the_written_module_and_local_binding() {
    let result = extract_tree_sitter("m.py", "from pkg.mod import task as other\n", &PythonExtractor);
    let imports: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| r.reference_name.as_str())
        .collect();
    assert_eq!(imports, ["pkg.mod", "other"]);
}
