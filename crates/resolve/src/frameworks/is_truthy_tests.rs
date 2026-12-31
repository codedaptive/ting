// codechi:test zut
use super::is_truthy::is_truthy;
use serde_json::json;

// Fork svelte.ts:60, astro.ts:38: JavaScript's falsy values are `null`, `false`, `0` and `""`.
#[test]
fn zut_falsy_values_are_null_false_zero_and_empty_string() {
    assert!(!is_truthy(&json!(null)));
    assert!(!is_truthy(&json!(false)));
    assert!(!is_truthy(&json!(0)));
    assert!(!is_truthy(&json!(0.0)));
    assert!(!is_truthy(&json!("")));
}

// Every object and array is truthy in JavaScript, even an empty one.
#[test]
fn zut_objects_arrays_non_empty_strings_and_non_zero_numbers_are_truthy() {
    assert!(is_truthy(&json!({})));
    assert!(is_truthy(&json!([])));
    assert!(is_truthy(&json!("^4.0.0")));
    assert!(is_truthy(&json!(1)));
    assert!(is_truthy(&json!(-2.5)));
    assert!(is_truthy(&json!(true)));
}
