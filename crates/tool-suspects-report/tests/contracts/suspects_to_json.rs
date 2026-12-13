use crate::test_suspect::sample;
use tool_suspects_report::suspects_to_json;

#[test]
fn json_key_order_nulls_and_integral_confidence_match_fork() {
    assert_eq!(suspects_to_json(&[sample(1.0)]).to_string(), concat!(
        "{\"version\":1,\"suspects\":[{\"targetId\":\"t\",\"targetName\":\"f\",",
        "\"targetQualifiedName\":\"T::f\",\"targetKind\":\"method\",\"targetFile\":\"t.rs\",",
        "\"targetLine\":3,\"language\":\"rust\",\"flags\":[\"low-confidence\"],\"definitions\":2,",
        "\"score\":1,\"edgeCount\":1,\"edges\":[{\"callerId\":\"c\",\"callerName\":\"call\",",
        "\"callerFile\":\"c.rs\",\"line\":null,\"refName\":null,\"resolvedBy\":\"fuzzy\",",
        "\"confidence\":1,\"flags\":[\"low-confidence\"]}]}]}"
    ));
}

#[test]
fn json_nonfinite_confidence_is_null_and_negative_zero_is_zero() {
    assert_eq!(suspects_to_json(&[sample(f64::NAN)])["suspects"][0]["edges"][0]["confidence"], serde_json::Value::Null);
    assert_eq!(suspects_to_json(&[sample(f64::INFINITY)])["suspects"][0]["edges"][0]["confidence"], serde_json::Value::Null);
    assert_eq!(suspects_to_json(&[sample(-0.0)])["suspects"][0]["edges"][0]["confidence"].to_string(), "0");
}
