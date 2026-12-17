// codechi:test rit
use super::{test_support::*, ErlangExtractor};
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared::EdgeKind;

#[test]
fn reusing_an_adapter_for_the_same_path_never_reuses_exports_or_clause_merge_or_server_macros() {
    let extractor = ErlangExtractor::default();
    let first = extract_tree_sitter(
        "src/m.erl",
        "-module(m). -export([f/0]). -define(S, other). f() -> gen_server:call(?S, go).",
        &extractor,
    );
    assert_eq!(named(&first, "f").is_exported, Some(true));
    let second = extract_tree_sitter(
        "src/m.erl",
        "-module(m). f() -> gen_server:call(?S, go).",
        &extractor,
    );
    assert_eq!(named(&second, "f").is_exported, Some(false));
    assert!(!references(&second, EdgeKind::Calls).contains(&"other::handle_call/3"));
}
