// codechi:test zut
use super::RemoveAnswer;

#[test]
fn remove_answer_round_trips_its_wire_json() {
    let rows = [
        (RemoveAnswer { removed: true, kept: vec!["keep.txt".into()] }, r#"{"removed":true,"kept":["keep.txt"]}"#),
        (RemoveAnswer { removed: false, kept: vec![] }, r#"{"removed":false,"kept":[]}"#),
    ];
    for (answer, json) in rows {
        assert_eq!(serde_json::to_string(&answer).unwrap(), json);
        assert_eq!(serde_json::from_str::<RemoveAnswer>(json).unwrap(), answer, "{json}");
    }
}
