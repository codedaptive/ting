// codechi:test zut
use super::test_support::{named, run};
use ::shared::NodeKind;

#[test]
fn an_event_is_a_field_signed_by_its_declaration() {
    let result = run("contract C {\n    event Deposited(address indexed user, uint256 amount);\n}");
    let event = named(&result, NodeKind::Field, "Deposited");
    assert_eq!(event.signature.as_deref(), Some("event Deposited(address indexed user, uint256 amount);"));
    assert_eq!(event.qualified_name, "C::Deposited");
}

#[test]
fn an_error_is_a_field_signed_by_its_declaration() {
    let result = run("contract C { error NotOwner(); }");
    assert_eq!(named(&result, NodeKind::Field, "NotOwner").signature.as_deref(), Some("error NotOwner();"));
}

#[test]
fn the_signature_keeps_the_first_200_utf16_units() {
    // "event E(uint256 /* " is 19 units and each "é" one, so units 198-199 are a whole "𝔸" and unit 200 the first
    // half of the next, which the cut splits.
    let comment = format!("{}{}", "é".repeat(178), "𝔸".repeat(10));
    let result = run(&format!("contract C {{ event E(uint256 /* {comment} */ a); }}"));
    let signature = named(&result, NodeKind::Field, "E").signature.clone().unwrap();
    assert_eq!(signature.encode_utf16().count(), 200);
    assert!(signature.ends_with("é𝔸\u{FFFD}"), "{signature}");
}
