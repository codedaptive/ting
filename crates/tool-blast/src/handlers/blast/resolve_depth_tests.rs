// codechi:test zut
use super::resolve_depth;
use serde_json::json;

#[test]
fn hexadecimal_string_reads_as_its_number() {
    assert_eq!(resolve_depth(Some(&json!("0x10"))), Ok(Some(16)));
}

#[test]
fn a_depth_past_u32_saturates() {
    assert_eq!(resolve_depth(Some(&json!(1e12))), Ok(Some(u32::MAX)));
}

#[test]
fn a_padded_string_reads_as_its_number() {
    // JavaScript's Number(" 3 ") is 3.
    assert_eq!(resolve_depth(Some(&json!(" 3 "))), Ok(Some(3)));
}

#[test]
fn a_whole_float_is_named_without_a_fraction() {
    // JavaScript's String(0.0) is "0".
    assert_eq!(
        resolve_depth(Some(&json!(0.0))),
        Err("✗ --depth must be a positive number or \"all\", got \"0\"".to_string())
    );
}

#[test]
fn a_fraction_below_one_is_named_as_given() {
    assert_eq!(
        resolve_depth(Some(&json!(0.5))),
        Err("✗ --depth must be a positive number or \"all\", got \"0.5\"".to_string())
    );
}
