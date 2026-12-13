use serde_json::{from_value, json, to_value};
use tool_protocol::{PathsSync, RefusalReason};

#[test]
fn wire() {
    let wire = json!({
        "accepted":["a","b"],"changed":1,
        "refused":[{"path":"../x","reason":"outsideRoot"},
                   {"path":"z.data","reason":"notIndexable"},
                   {"path":"a.log","reason":"ignored"}]
    });
    let answer: PathsSync = from_value(wire.clone()).unwrap();
    assert_eq!(answer.accepted, ["a", "b"]);
    assert_eq!(answer.changed, 1);
    assert_eq!(answer.refused[0].reason, RefusalReason::OutsideRoot);
    assert_eq!(answer.refused[1].reason, RefusalReason::NotIndexable);
    assert_eq!(answer.refused[2].reason, RefusalReason::Ignored);
    assert_eq!(to_value(answer).unwrap(), wire);
}

#[test]
fn unknown_reason() {
    assert!(from_value::<RefusalReason>(json!("unknown")).is_err());
}
