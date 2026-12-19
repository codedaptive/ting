// codechi:test zut
use crate::orphans::is_guess;
use serde_json::json;

#[test]
fn call_guess_uses_resolution_rules_and_the_edges_target_path() {
    for (mut metadata, source, target, expected) in [
        (json!({"resolvedBy":"exact-match", "confidence":0.9}), "a", "b", true),
        (json!({"resolvedBy":"exact-match", "confidence":0.4}), "a", "a", false),
        (json!({"resolvedBy":"fuzzy", "confidence":1.0}), "a", "a", true),
        (json!({"resolvedBy":"instance-method", "confidence":0.85}), "a", "a", true),
        (json!({"resolvedBy":"instance-method", "confidence":0.9}), "a", "b", false),
        (json!({"resolvedBy":"instance-method"}), "a", "b", false),
        (json!({"resolvedBy":"import"}), "a", "b", false),
    ] {
        assert_eq!(is_guess("calls", metadata.as_object(), source, target), expected, "{metadata}");
        metadata["typeQualified"] = json!(true);
        assert_eq!(is_guess("references", metadata.as_object(), source, target), expected, "{metadata}");
    }
    assert!(!is_guess("calls", None, "a", "b"));
}

#[test]
fn non_calls_use_confidence_boundaries_even_for_unknown_kinds() {
    for (kind, metadata, expected) in [
        ("references", json!({"resolvedBy":"fuzzy", "confidence":1.0}), true),
        ("references", json!({"resolvedBy":"exact-match", "confidence":0.899}), true),
        ("references", json!({"resolvedBy":"exact-match", "confidence":0.9}), false),
        ("imports", json!({"confidence":0.699}), true),
        ("imports", json!({"confidence":0.7}), false),
        ("unknown", json!({"confidence":0.5}), true),
        ("references", json!({"confidence":"0.5"}), false),
    ] {
        assert_eq!(is_guess(kind, metadata.as_object(), "a", "b"), expected, "{kind} {metadata}");
    }
    let plain = json!({"resolvedBy":"exact-match", "confidence":0.4, "typeQualified":false});
    assert!(is_guess("references", plain.as_object(), "a", "a"));
    assert!(!is_guess("references", None, "a", "b"));
}
