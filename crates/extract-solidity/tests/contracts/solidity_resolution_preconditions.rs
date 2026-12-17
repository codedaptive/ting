//! Extraction inputs to resolve's fork tests: resolve must choose the line-8 `_checkRole` overload for the line-5
//! call (`solidity-overload-calls.test.ts:44-48`) and Context's `_msgSender`, not the sibling override, for Governor
//! (`solidity-erlang-call-scope.test.ts:91-93`). These tests do not assert resolved edges.
use ::shared_model::NodeKind;
use extract_golden::named;
use crate::solidity_support::{extract_solidity, CALLS, EXTENDS};

// solidity-overload-calls.test.ts:19-29,44-48
#[test]
fn solidity_overload_methods_and_call() {
    let r = extract_solidity("contracts/access/AccessControl.sol", include_str!("../../../extract-golden/tests/extract/fixtures/solidity/AccessControl.sol"));
    let methods: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Method && n.name == "_checkRole").collect();
    assert_eq!(methods.len(), 2);
    assert_eq!(methods.iter().map(|n| (n.start_line, n.qualified_name.as_str())).collect::<Vec<_>>(), [(4, "AccessControl::_checkRole"), (8, "AccessControl::_checkRole")]);
    assert!(r.unresolved_references.iter().any(|x| x.reference_kind == CALLS && x.reference_name == "_checkRole" && x.line == 5 && x.from_node_id == methods[0].id));
}

// solidity-erlang-call-scope.test.ts:23-50,91-93
#[test]
fn solidity_inherited_scope_preconditions() {
    let context = extract_solidity("contracts/Context.sol", include_str!("../../../extract-golden/tests/extract/fixtures/solidity/Context.sol"));
    let erc = extract_solidity("contracts/ERC2771Context.sol", include_str!("../../../extract-golden/tests/extract/fixtures/solidity/ERC2771Context.sol"));
    let governor = extract_solidity("contracts/Governor.sol", include_str!("../../../extract-golden/tests/extract/fixtures/solidity/Governor.sol"));
    assert_eq!(named(&context, NodeKind::Method, "_msgSender").unwrap().qualified_name, "Context::_msgSender");
    assert_eq!(named(&erc, NodeKind::Method, "_msgSender").unwrap().qualified_name, "ERC2771Context::_msgSender");
    for (r, name) in [(&erc, "ERC2771Context"), (&governor, "Governor")] {
        let owner = named(r, NodeKind::Class, name).unwrap();
        assert!(r.unresolved_references.iter().any(|x| x.reference_kind == EXTENDS && x.reference_name == "Context" && x.from_node_id == owner.id));
        named(r, NodeKind::Import, "./Context.sol").unwrap();
    }
    let cast = named(&governor, NodeKind::Method, "castVote").unwrap();
    assert!(governor.unresolved_references.iter().any(|x| x.reference_kind == CALLS && x.reference_name == "_msgSender" && x.line == 7 && x.from_node_id == cast.id));
}
