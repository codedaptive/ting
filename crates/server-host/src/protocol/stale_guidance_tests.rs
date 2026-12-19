use super::stale_guidance::stale_guidance;
use serde_json::json;

#[test]
fn only_layer_guidance_in_text_or_json() {
    let note = "The index layer for /layer is being brought up to date over its base's new revision abc, so it has no answer yet: call again shortly.";
    for (answer, expected) in [
        (format!("{note}\n\nIndex: /layer"), true),
        (json!({"message":note}).to_string(), true),
        (json!({"source":note}).to_string(), false),
        (format!("42: {note}"), false),
        ("query not run".to_owned(), false),
    ] {
        assert_eq!(stale_guidance(&answer), expected, "{answer}");
    }
}
