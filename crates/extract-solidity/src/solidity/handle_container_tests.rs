// codechi:test zut
use super::test_support::{named, references, run};
use ::shared::EdgeKind;
use ::shared::NodeKind;

#[test]
fn a_contract_extends_each_ancestor_from_its_own_node_at_its_start() {
    let result = run("pragma solidity ^0.8.0;\n  contract Token is ERC20, Ownable {}");
    let token = named(&result, NodeKind::Class, "Token");
    let extends: Vec<_> = references(&result, EdgeKind::Extends)
        .into_iter()
        .map(|r| (r.from_node_id.as_str(), r.reference_name.as_str(), r.line, r.column))
        .collect();
    assert_eq!(
        extends,
        [(token.id.as_str(), "ERC20", 2, 2), (token.id.as_str(), "Ownable", 2, 2)]
    );
}

#[test]
fn an_interface_is_an_interface_node() {
    let result = run("interface IVault { function f() external; }");
    named(&result, NodeKind::Interface, "IVault");
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Class));
}

#[test]
fn a_library_is_a_class_node() {
    let result = run("library SafeMath {}");
    named(&result, NodeKind::Class, "SafeMath");
}

#[test]
fn body_members_are_scoped_under_the_container() {
    let result = run("contract Vault { address public owner; function f() public {} }");
    assert_eq!(named(&result, NodeKind::Field, "owner").qualified_name, "Vault::owner");
    assert_eq!(named(&result, NodeKind::Method, "f").qualified_name, "Vault::f");
}

#[test]
fn the_container_is_created_once() {
    let result = run("contract Vault {}");
    assert_eq!(result.nodes.iter().filter(|n| n.name == "Vault" && n.kind == NodeKind::Class).count(), 1);
}
