mod csharp_extractor;
mod csharp_hooks;
mod csharp_metadata;

fn parse(source: &str) -> ::tree_sitter::Tree {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("csharp").unwrap()).unwrap();
    parser.parse(source, None).unwrap()
}
