// codechi:test zut
//! The ABI-13 `tree-sitter-nix` 0.3.0 crate parses each fixture to the same tree as the fork's ABI-15 wasm.
//!
//! How the goldens (`fixtures/*.fork-sexp`) were recorded: the fork's own `tree-sitter-nix.wasm` (ABI 15, sha256
//! 4acffa1c013df751193a21ce429777ca214c7d3a7e3665085b6df00dad8869f0, byte-identical to
//! 4fdda779:src/extraction/wasm/tree-sitter-nix.wasm), loaded by web-tree-sitter 0.25.10, parsed each `.nix` fixture,
//! and `rootNode.toString()` was written out. `extraction_case_1..6` are the Nix sources of the fork's
//! `__tests__/extraction.test.ts:330-467`, `resolution_configuration` and `resolution_alpha` those of
//! `__tests__/resolution.test.ts:6121-6149` and `6179-6232`, and `grammar_coverage.nix` is a hand-written input covering the rest of the grammar.

use ::extract_base::tree_sitter::LanguageExtractor;
use ::extract_nix::nix::NixExtractor;

const FIXTURES: [&str; 9] = [
    "extraction_case_1",
    "extraction_case_2",
    "extraction_case_3",
    "extraction_case_4",
    "extraction_case_5",
    "extraction_case_6",
    "grammar_coverage",
    "resolution_alpha",
    "resolution_configuration",
];

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn every_fixture_parses_to_the_fork_wasm_tree() {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&NixExtractor.grammar()).expect("tree-sitter-nix loads");
    for name in FIXTURES {
        let tree = parser.parse(fixture(&format!("{name}.nix")), None).expect("parse");
        assert!(!tree.root_node().has_error(), "{name}: tree has an error");
        let golden = fixture(&format!("{name}.fork-sexp"));
        assert_eq!(tree.root_node().to_sexp(), golden.trim_end_matches('\n'), "{name}");
    }
}
