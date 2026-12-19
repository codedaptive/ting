// codechi:test zit
use super::{ToolContent, ToolResult};
use serde_json::json;

#[test]
fn is_error_is_on_the_wire_only_when_set() {
    let ok = ToolResult {
        content: vec![ToolContent {
            kind: "text".into(),
            text: "a".into(),
        }],
        is_error: false,
        kind: super::AnswerKind::Answer,
    };
    let stale = ToolResult { kind: super::AnswerKind::StaleLayerGuidance, ..ok.clone() };
    let wire = serde_json::to_value(stale).unwrap();
    assert_eq!(wire, serde_json::to_value(&ok).unwrap());
    assert_eq!(serde_json::from_value::<ToolResult>(wire).unwrap(), ok);
    assert_eq!(
        serde_json::to_value(&ok).unwrap(),
        json!({"content": [{"type": "text", "text": "a"}]})
    );
    let err = ToolResult {
        is_error: true,
        ..ok.clone()
    };
    assert_eq!(
        serde_json::to_value(&err).unwrap(),
        json!({"content": [{"type": "text", "text": "a"}], "isError": true})
    );
}

#[test]
fn reads_back_with_or_without_is_error() {
    let r: ToolResult = serde_json::from_value(json!({"content": []})).unwrap();
    assert!(!r.is_error);
    let r: ToolResult = serde_json::from_value(json!({"content": [], "isError": true})).unwrap();
    assert!(r.is_error);
}
