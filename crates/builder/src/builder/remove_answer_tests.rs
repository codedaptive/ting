// codechi:test zut
use super::RemoveAnswer;

#[test]
fn remove_answer_round_trips_its_wire_json() {
    let rows = [
        (
            RemoveAnswer {
                removed: true,
                kept: vec!["keep.txt".into()],
                kept_reasons: [("keep.txt".to_string(), "foreign".to_string())].into(),
                unlinked: vec![],
            },
            r#"{"removed":true,"kept":["keep.txt"],"keptReasons":{"keep.txt":"foreign"},"unlinked":[]}"#,
        ),
        (
            RemoveAnswer { removed: true, ..Default::default() },
            r#"{"removed":true,"kept":[],"keptReasons":{},"unlinked":[]}"#,
        ),
    ];
    for (answer, json) in rows {
        assert_eq!(serde_json::to_string(&answer).unwrap(), json);
        assert_eq!(serde_json::from_str::<RemoveAnswer>(json).unwrap(), answer, "{json}");
    }
}
