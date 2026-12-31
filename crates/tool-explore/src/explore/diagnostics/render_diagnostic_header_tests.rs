// codechi:test rit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
use super::*;
#[test]
fn contract() {
    let r = diag().build_report("", 0, 13000, 0);
    let text = render_diagnostic_header(&r).join("\n");
    assert!(text.contains("Ting explore diagnostic — \"q\""));
    assert!(text.contains("nothing cliffed"));
}

#[test]
fn nav_rework_header_matches_js_rounding_and_plain_line_numbers() {
    let mut r = diag().build_report("", 0, 13000, 0);
    r["envelope"]["sourceShare"] = serde_json::json!(0.0125);
    r["selection"]["scoreFloor"] = serde_json::json!(1.25);
    r["selection"]["graphGateThreshold"] = serde_json::json!(0.015625);
    r["allocation"]["cliffAt"] = serde_json::json!(1.125);
    r["session"] = serde_json::json!({"callIndex":2,"priorCalls":1,"priorResponseChars":1234,
        "priorFiles":[{"path":"large.rs","bytes":1234,"ranges":[[1000,1500],[2000,2000]]}]});
    let text = render_diagnostic_header(&r).join("\n");
    assert!(text.contains("source 0 (1.3%)"), "{text}");
    assert!(text.contains("score floor (>=1.3)"), "{text}");
    assert!(text.contains("graph >= 0.01563"), "{text}");
    assert!(text.contains("cliff at weight 1.13"), "{text}");
    assert!(text.contains("1,234 chars · L1000-1500,2000"), "{text}");
}
