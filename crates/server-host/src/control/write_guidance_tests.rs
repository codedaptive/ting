// codechi:test zut
use super::write_guidance::write_guidance;
use serde_json::json;

#[test]
fn zut_write_guidance_is_the_replys_lineage_guidance_text() {
    for (case, reply, expected) in [
        ("present", json!({"lineageGuidance": "/r has 9 lineage levels"}), Some("/r has 9 lineage levels".to_string())),
        ("absent", json!({"routed": true, "result": {"building": true}}), None),
        ("not a string", json!({"lineageGuidance": 9}), None),
        ("inside the result", json!({"routed": true, "result": {"lineageGuidance": "/r has 9 lineage levels"}}), None),
    ] {
        assert_eq!(write_guidance(&reply), expected, "{case}");
    }
}
