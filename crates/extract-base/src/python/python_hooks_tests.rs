// codechi:test zit
// Fork 4fdda779 languages/python.ts:29-52: the docstring hook reads the module's docstring.
use super::parse_python_tests::parse;
use super::PythonExtractor;
use crate::tree_sitter::{LanguageHooks, WalkSource};

#[test]
fn zut_the_docstring_hook_reads_the_module_root() {
    let source = "\"\"\"Module guide.\"\"\"\n";
    let tree = parse(source);
    assert_eq!(PythonExtractor.body_docstring(tree.root_node(), &WalkSource::utf8(source)).as_deref(), Some("Module guide."));
}
