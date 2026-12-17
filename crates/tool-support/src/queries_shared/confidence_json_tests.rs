// codechi:test zut
use super::confidence_json::confidence_json;

#[test]
fn integral_values_print_as_integers() {
    assert_eq!(confidence_json(1.0).to_string(), "1");
    assert_eq!(confidence_json(-3.0).to_string(), "-3");
    assert_eq!(confidence_json(-0.0).to_string(), "0");
    assert_eq!(
        confidence_json(9_007_199_254_740_992.0).to_string(),
        "9007199254740992"
    );
}

#[test]
fn fractions_stay_floats_and_non_finite_is_null() {
    assert_eq!(confidence_json(0.7).to_string(), "0.7");
    assert!(confidence_json(9_007_199_254_740_994.0).is_f64());
    assert_eq!(confidence_json(f64::NAN), serde_json::Value::Null);
    assert_eq!(confidence_json(f64::NEG_INFINITY), serde_json::Value::Null);
}
