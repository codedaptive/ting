use tree_sitter::Node;

pub fn with_syntax<T>(grammar: &str, source: &str, f: impl FnOnce(Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for(grammar).unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    f(tree.root_node())
}
