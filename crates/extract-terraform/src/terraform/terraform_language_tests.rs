// codechi:test zit
//! The Terraform language reported by its extractor configuration.

use super::TerraformExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

// __tests__/extraction.test.ts:13134: Terraform resource nodes carry the Terraform language.
#[test]
fn terraform_extractor_reports_terraform_language() {
    assert_eq!(TerraformExtractor::default().language(), Language::Terraform);
}

#[test]
fn the_vendored_terraform_grammar_loads_into_a_parser() {
    let mut parser = ::tree_sitter::Parser::new();
    assert!(parser.set_language(&TerraformExtractor.grammar()).is_ok());
}

/// Our native parse in the format of `fixtures/wasm_tree_dump.mjs`: pre-order over all children,
/// `<depth> <type> <named 0|1> <startRow>:<startCol>-<endRow>:<endCol>[ MISSING]`. Columns are bytes here and UTF-16
/// units in web-tree-sitter; the fixtures are ASCII, so they agree.
fn native_tree_dump(source: &str) -> (String, bool) {
    fn walk(node: ::tree_sitter::Node, depth: usize, out: &mut String) {
        let (s, e) = (node.start_position(), node.end_position());
        let missing = if node.is_missing() { " MISSING" } else { "" };
        let named = u8::from(node.is_named());
        out.push_str(&format!("{depth} {} {named} {}:{}-{}:{}{missing}\n", node.kind(), s.row, s.column, e.row, e.column));
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            walk(child, depth + 1, out);
        }
    }
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&TerraformExtractor.grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut out = String::new();
    walk(tree.root_node(), 0, &mut out);
    (out, tree.root_node().has_error())
}

/// The vendored C grammar parses each fixture to the same tree, node for node, as the fork's wasm grammar
/// (the expected dumps were written by `fixtures/wasm_tree_dump.mjs`, whose header gives the command).
#[test]
#[ignore = "reads fixtures from disk"]
fn the_vendored_grammar_parses_the_fixtures_as_the_forks_wasm_does() {
    let fixtures = [
        ("main.tf", include_str!("../../fixtures/main.tf"), include_str!("../../fixtures/main.tf.wasm-tree")),
        (
            "terraform.tfvars",
            include_str!("../../fixtures/terraform.tfvars"),
            include_str!("../../fixtures/terraform.tfvars.wasm-tree"),
        ),
    ];
    for (name, source, wasm_tree) in fixtures {
        let (native, has_error) = native_tree_dump(source);
        assert!(!has_error, "{name} parses with an error");
        let (native_lines, wasm_lines): (Vec<&str>, Vec<&str>) = (native.lines().collect(), wasm_tree.lines().collect());
        for (i, (ours, theirs)) in native_lines.iter().zip(&wasm_lines).enumerate() {
            assert_eq!(ours, theirs, "{name} node {i}");
        }
        assert_eq!(native_lines.len(), wasm_lines.len(), "{name} node count");
    }
}
