//! Compare native Solidity CSTs with web-tree-sitter 0.25.10 and the fork's tree-sitter-wasms Solidity grammar.
//! Fixtures port 4fdda779 `__tests__/extraction.test.ts:10749-10802,10888-10892,10936-10941`,
//! `__tests__/solidity-overload-calls.test.ts:19-29`, and `__tests__/solidity-erlang-call-scope.test.ts:23-50`.
use extract_base_context::LanguageExtractor;
use extract_solidity::solidity::SolidityExtractor;

#[test]
fn solidity_native_parse_matches_fork_wasm_without_errors() {
    let fixtures = [
        (
            "Vault",
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/Vault.sol"),
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/Vault.sexp"),
        ),
        (
            "consts",
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/consts.sol"),
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/consts.sexp"),
        ),
        (
            "MyToken",
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/MyToken.sol"),
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/MyToken.sexp"),
        ),
        (
            "AccessControl",
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/AccessControl.sol"),
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/AccessControl.sexp"),
        ),
        (
            "Context",
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/Context.sol"),
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/Context.sexp"),
        ),
        (
            "ContractConstant",
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/ContractConstant.sol"),
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/ContractConstant.sexp"),
        ),
        (
            "ERC2771Context",
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/ERC2771Context.sol"),
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/ERC2771Context.sexp"),
        ),
        (
            "Governor",
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/Governor.sol"),
            include_str!("../../extract-golden/tests/extract/fixtures/solidity/Governor.sexp"),
        ),
    ];
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&SolidityExtractor.grammar()).unwrap();
    for (name, source, golden) in fixtures {
        let tree = parser.parse(source, None).unwrap();
        assert!(!tree.root_node().has_error(), "{name}: {}", tree.root_node().to_sexp());
        assert_eq!(tree.root_node().to_sexp(), golden.trim_end(), "{name}");
    }
}
