// codechi:test zit
use super::{is_function_value, RawMember};

fn value_is_function(value: &str, shorthand: bool) -> bool {
    let m = RawMember { name: "m".into(), start: 0, value_at: 0, end: value.len(), shorthand };
    is_function_value(value.as_bytes(), &m)
}

#[test]
fn shorthands_functions_and_arrows() {
    assert!(value_is_function("() {}", true));
    assert!(value_is_function(" function () {}", false));
    assert!(value_is_function("\n  async function named() {}", false));
    assert!(value_is_function(" (value) => value.length > 0", false));
    assert!(value_is_function(" async (a, b) => a", false));
    assert!(value_is_function(" v => v", false));
    assert!(value_is_function(" async => 1", false), "`async` alone is the parameter");
}

#[test]
fn other_values_are_not() {
    assert!(!value_is_function(" 'onLoading'", false));
    assert!(!value_is_function(" { handler() {} }", false));
    assert!(!value_is_function(" functional", false));
    assert!(!value_is_function(" String", false));
}
