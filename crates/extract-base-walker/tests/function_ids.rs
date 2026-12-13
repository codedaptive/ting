use extract_base_context::LanguageExtractor;
use extract_base_walker::extract_tree_sitter;
use shared::{Language, NodeKind};

struct RustFunctions;

impl LanguageExtractor for RustFunctions {
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for("rust").unwrap()
    }
    fn language(&self) -> Language {
        Language::Rust
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_item"]
    }
}

#[test]
fn same_name_functions_on_different_lines_get_different_ids() {
    let result = extract_tree_sitter("src/sample.rs", "fn f() {}\nfn f() {}\n", &RustFunctions);
    let ids: Vec<_> = result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Function && n.name == "f")
        .map(|n| n.id.as_str())
        .collect();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
}
