// codechi:test rit
//! Solidity extraction cases from fork 4fdda779 `__tests__/extraction.test.ts`.
use ::shared::{Language, NodeKind, Visibility};
use crate::solidity_support::{extract_solidity, named, CALLS, EXTENDS, VAULT};

// extraction.test.ts:10805-10807
#[test]
fn solidity_detection() {
    assert_eq!(::source_files::detect_language("contracts/Vault.sol", None, None, None), Language::Solidity);
}

// extraction.test.ts:10809-10812; the public source-file surface exposes recognition.
#[test]
fn solidity_is_a_source_file() {
    assert!(::source_files::is_source_file("contracts/Vault.sol", None, None));
}

// extraction.test.ts:10816-10826
#[test]
fn solidity_containers() {
    let r = extract_solidity("Vault.sol", VAULT);
    assert_eq!(named(&r, NodeKind::Interface, "IVault").language, Language::Solidity);
    named(&r, NodeKind::Class, "Vault");
    named(&r, NodeKind::Class, "SafeMath");
}

// extraction.test.ts:10828-10840
#[test]
fn solidity_extends_from_vault() {
    let r = extract_solidity("Vault.sol", VAULT);
    let vault = named(&r, NodeKind::Class, "Vault");
    let refs: Vec<_> = r.unresolved_references.iter().filter(|x| x.reference_kind == EXTENDS && x.reference_name == "IVault").collect();
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].from_node_id, vault.id);
}

// extraction.test.ts:10844-10864
#[test]
fn solidity_methods_signatures_and_visibility() {
    let r = extract_solidity("Vault.sol", VAULT);
    for name in ["deposit", "withdraw", "add", "onlyOwner", "constructor"] { named(&r, NodeKind::Method, name); }
    let signature = named(&r, NodeKind::Method, "add").signature.as_deref().unwrap();
    for part in ["uint256 a", "internal", "pure", "returns (uint256)"] { assert!(signature.contains(part), "{signature}"); }
    assert_eq!(named(&r, NodeKind::Method, "deposit").visibility, Some(Visibility::Public));
}

// extraction.test.ts:10868-10874
#[test]
fn solidity_struct_enum_and_members() {
    let r = extract_solidity("Vault.sol", VAULT);
    named(&r, NodeKind::Struct, "UserInfo");
    named(&r, NodeKind::Enum, "Status");
    for name in ["Active", "Frozen", "Closed"] { named(&r, NodeKind::EnumMember, name); }
}

// extraction.test.ts:10876-10885
#[test]
fn solidity_fields() {
    let r = extract_solidity("Vault.sol", VAULT);
    for name in ["token", "users", "owner", "balance", "lastDeposit", "Deposited", "Withdrawn", "NotOwner"] { named(&r, NodeKind::Field, name); }
}

// extraction.test.ts:10887-10895
#[test]
fn solidity_file_constant() {
    let r = extract_solidity("consts.sol", include_str!("fixtures/solidity/consts.sol"));
    named(&r, NodeKind::Constant, "FILE_CONST");
}

// extraction.test.ts:10899-10904
#[test]
fn solidity_import_path() {
    let r = extract_solidity("Vault.sol", VAULT);
    named(&r, NodeKind::Import, "@openzeppelin/contracts/token/ERC20/IERC20.sol");
}

// extraction.test.ts:10906-10917
#[test]
fn solidity_emit_revert_and_library_calls() {
    let r = extract_solidity("Vault.sol", VAULT);
    let names: Vec<_> = r.unresolved_references.iter().filter(|x| x.reference_kind == CALLS).map(|x| x.reference_name.as_str()).collect();
    assert!(names.contains(&"Deposited"));
    assert!(names.contains(&"NotOwner"));
    assert!(names.contains(&"add") || names.contains(&"balance.add"));
}

// extraction.test.ts:10919-10931
#[test]
fn solidity_modifier_call_from_withdraw() {
    let r = extract_solidity("Vault.sol", VAULT);
    let withdraw = named(&r, NodeKind::Method, "withdraw");
    assert!(r.unresolved_references.iter().any(|x| x.reference_kind == CALLS && x.reference_name == "onlyOwner" && x.from_node_id == withdraw.id));
}

// extraction.test.ts:10933-10948
#[test]
fn solidity_base_constructor_and_modifier_calls() {
    let r = extract_solidity("MyToken.sol", include_str!("fixtures/solidity/MyToken.sol"));
    let names: Vec<_> = r.unresolved_references.iter().filter(|x| x.reference_kind == CALLS).map(|x| x.reference_name.as_str()).collect();
    for name in ["ERC20", "Ownable", "onlyRole"] { assert!(names.contains(&name), "missing {name}: {names:?}"); }
}
