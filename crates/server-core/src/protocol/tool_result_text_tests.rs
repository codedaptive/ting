// codechi:test zit
use super::ToolResult;
use serde_json::json;

#[test]
fn is_one_text_content_and_not_an_error() {
    let r = ToolResult::text("hello");
    assert_eq!(
        serde_json::to_value(&r).unwrap(),
        json!({"content": [{"type": "text", "text": "hello"}]})
    );
}
