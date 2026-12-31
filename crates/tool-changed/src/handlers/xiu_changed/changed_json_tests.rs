// codechi:test zut
use super::changed_json;
use serde_json::json;

#[test]
fn zut_changed_json() {
    for (name, accepted, refused, changed, expected) in [
        (
            "accepted, refused and count",
            vec!["src/a.rs".to_string()],
            vec![
                ("../x.rs", "This path is outside the project's folder."),
                ("b.png", "Ting does not index this kind of file."),
            ],
            1,
            json!({
                "accepted": ["src/a.rs"],
                "refused": [
                    {"path": "../x.rs", "reason": "This path is outside the project's folder."},
                    {"path": "b.png", "reason": "Ting does not index this kind of file."}
                ],
                "changed": 1
            }),
        ),
        (
            "empty",
            vec![],
            vec![],
            0,
            json!({"accepted": [], "refused": [], "changed": 0}),
        ),
    ] {
        assert_eq!(
            changed_json(&accepted, &refused, changed),
            expected,
            "{name}"
        );
    }
}
