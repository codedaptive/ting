// codechi:test rit
use super::chain::Chain;
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::swift_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_supertype_an_owner_names_as_written_or_module_qualified() {
    let ctx = swift_project(&[("A.swift", "class Base {}\nprotocol P {}\n")]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let chain: Chain = vec![("Base".into(), Vec::new()), ("P".into(), Vec::new())];
    assert_eq!(t.chain_key("Base", &chain).as_deref(), Some("Base"));
    assert_eq!(t.chain_key("Kit::P", &chain).as_deref(), Some("P"));
    assert_eq!(t.chain_key("Other", &chain), None);
}
