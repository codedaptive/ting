// codechi:test zut
use super::ToolContent;
use serde_json::json;

#[test]
fn serializes_with_the_type_key() {
    let c = ToolContent {
        kind: "text".into(),
        text: "hi".into(),
    };
    assert_eq!(
        serde_json::to_value(&c).unwrap(),
        json!({"type": "text", "text": "hi"})
    );
    let back: ToolContent = serde_json::from_value(json!({"type": "text", "text": "hi"})).unwrap();
    assert_eq!(back, c);
}
