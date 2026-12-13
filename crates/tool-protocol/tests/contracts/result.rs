use serde_json::{from_value, json, to_value};
use tool_protocol::ToolResult;

#[test]
fn one_text_item() {
    for text in ["", "λ\nsecond line"] {
        let result = ToolResult::text(text.to_owned());
        assert!(!result.is_error);
        assert_eq!(result.content.len(), 1);
        assert_eq!(result.content[0].kind, "text");
        assert_eq!(result.content[0].text, text);
    }
}

#[test]
fn success() {
    assert_eq!(
        to_value(ToolResult::text("a")).unwrap(),
        json!({"content":[{"type":"text","text":"a"}]})
    );
    for wire in [json!({"content":[]}), json!({"content":[], "isError":false})] {
        let result: ToolResult = from_value(wire).unwrap();
        assert!(!result.is_error);
        assert!(result.content.is_empty());
    }
}

#[test]
fn error() {
    let wire = json!({"content":[{"type":"text","text":"a"},{"type":"text","text":"b"}],"isError":true});
    let result: ToolResult = from_value(wire.clone()).unwrap();
    assert!(result.is_error);
    assert_eq!(result.content[1].text, "b");
    assert_eq!(to_value(result).unwrap(), wire);
}

#[test]
fn malformed() {
    for wire in [
        json!({}),
        json!({"content":[{"text":"a"}]}),
        json!({"content":[{"type":"text"}]}),
        json!({"content":[], "isError":1}),
    ] {
        assert!(from_value::<ToolResult>(wire).is_err());
    }
}
