//! Ordered answers from fork 4fdda779 `extractFromSource` (`src/extraction/tree-sitter.ts`), with its Solidity
//! cases checked against `__tests__/extraction.test.ts:10748-10950` before capture. Each JSON keeps every result
//! key except `durationMs` and node `updatedAt`; its arrays retain the fork's emission order. ContractConstant
//! isolates a contract-scope constant, which the fork's WASM parses as `state_variable_declaration`.
use ::serde::Serialize;
use ::serde_json::{json, Value};
use ::shared::ExtractionResult;
use crate::solidity_support::extract_solidity;

fn serialised<T: Serialize>(items: &[T]) -> Vec<Value> {
    items.iter().map(|item| ::serde_json::to_value(item).expect("serialise")).collect()
}

fn full_result(result: &ExtractionResult) -> Value {
    let nodes: Vec<Value> = result.nodes.iter().map(|node| {
        let mut value = ::serde_json::to_value(node).expect("serialise");
        if let Value::Object(map) = &mut value { map.remove("updatedAt"); }
        value
    }).collect();
    json!({
        "nodes": nodes,
        "edges": serialised(&result.edges),
        "unresolvedReferences": serialised(&result.unresolved_references),
        "errors": serialised(&result.errors),
    })
}

fn compare(path: &str, source: &str, expected: &str) {
    let result = extract_solidity(path, source);
    let golden: Value = ::serde_json::from_str(expected).expect("golden JSON");
    assert_eq!(full_result(&result), golden, "{path}");
}

// extraction.test.ts:10749-10802,10815-10885,10898-10931
#[test]
fn contracts_and_constants_match_ordered_fork_results() {
    compare("Vault.sol", include_str!("../../../extract/tests/extract/fixtures/solidity/Vault.sol"), include_str!("../../../extract/tests/extract/fixtures/solidity/Vault.json"));
    compare("MyToken.sol", include_str!("../../../extract/tests/extract/fixtures/solidity/MyToken.sol"), include_str!("../../../extract/tests/extract/fixtures/solidity/MyToken.json"));
    compare("consts.sol", include_str!("../../../extract/tests/extract/fixtures/solidity/consts.sol"), include_str!("../../../extract/tests/extract/fixtures/solidity/consts.json"));
    compare("ContractConstant.sol", include_str!("../../../extract/tests/extract/fixtures/solidity/ContractConstant.sol"), include_str!("../../../extract/tests/extract/fixtures/solidity/ContractConstant.json"));
}
