use crate::*;

#[test]
fn a_contract_extends_each_ancestor_from_its_own_node_at_its_start() {
    let result = run("pragma solidity ^0.8.0;\n  contract Token is ERC20, Lib.Ownable {}");
    let token = named(&result, NodeKind::Class, "Token").unwrap();
    let extends: Vec<_> = references(&result, EdgeKind::Extends)
        .into_iter()
        .map(|r| (r.from_node_id.as_str(), r.reference_name.as_str(), r.line, r.column))
        .collect();
    assert_eq!(extends, [(token.id.as_str(), "ERC20", 2, 2), (token.id.as_str(), "Ownable", 2, 2)]);
}

#[test]
fn body_members_are_scoped_under_the_container() {
    let result = run("contract Vault { address public owner; function f() public {} }");
    assert_eq!(named(&result, NodeKind::Field, "owner").unwrap().qualified_name, "Vault::owner");
    assert_eq!(named(&result, NodeKind::Method, "f").unwrap().qualified_name, "Vault::f");
}

#[test]
fn an_event_is_a_field_signed_by_its_declaration() {
    let result = run("contract C {\n    event Deposited(address indexed user, uint256 amount);\n}");
    let event = named(&result, NodeKind::Field, "Deposited").unwrap();
    assert_eq!(event.signature.as_deref(), Some("event Deposited(address indexed user, uint256 amount);"));
    assert_eq!(event.qualified_name, "C::Deposited");
}

#[test]
fn an_error_is_a_field_signed_by_its_declaration() {
    let result = run("contract C { error NotOwner(); }");
    assert_eq!(named(&result, NodeKind::Field, "NotOwner").unwrap().signature.as_deref(), Some("error NotOwner();"));
}

#[test]
fn the_signature_keeps_the_first_200_utf16_units() {
    // "event E(uint256 /* " is 19 units and each "é" one, so units 198-199 are a whole "𝔸" and unit 200 the first
    // half of the next, which the cut splits.
    let comment = format!("{}{}", "é".repeat(178), "𝔸".repeat(10));
    let result = run(&format!("contract C {{ event E(uint256 /* {comment} */ a); }}"));
    let signature = named(&result, NodeKind::Field, "E").unwrap().signature.clone().unwrap();
    assert_eq!(signature.encode_utf16().count(), 200);
    assert!(signature.ends_with("é𝔸\u{FFFD}"), "{signature}");
}

#[test]
fn struct_members_are_fields_under_the_struct() {
    let result = run("contract C { struct UserInfo { uint256 balance; uint256 lastDeposit; } }");
    assert_eq!(named(&result, NodeKind::Struct, "UserInfo").unwrap().qualified_name, "C::UserInfo");
    assert_eq!(named(&result, NodeKind::Field, "balance").unwrap().qualified_name, "C::UserInfo::balance");
    assert_eq!(named(&result, NodeKind::Field, "lastDeposit").unwrap().qualified_name, "C::UserInfo::lastDeposit");
}

#[test]
fn enum_values_are_members_under_the_enum() {
    let result = run("contract C { enum Status { Active, Frozen } }");
    assert_eq!(named(&result, NodeKind::Enum, "Status").unwrap().qualified_name, "C::Status");
    assert_eq!(named(&result, NodeKind::EnumMember, "Active").unwrap().qualified_name, "C::Status::Active");
    assert_eq!(named(&result, NodeKind::EnumMember, "Frozen").unwrap().qualified_name, "C::Status::Frozen");
}

#[test]
fn nameless_callables_become_methods() {
    let result = run("contract C { constructor() {} fallback() external {} receive() external payable {} }");
    for name in ["constructor", "fallback", "receive"] {
        assert_eq!(named(&result, NodeKind::Method, name).unwrap().qualified_name, format!("C::{name}"));
    }
}

#[test]
fn a_file_level_constant_is_a_constant() {
    let result = run("uint256 constant FILE_CONST = 42;");
    named(&result, NodeKind::Constant, "FILE_CONST").unwrap();
}
