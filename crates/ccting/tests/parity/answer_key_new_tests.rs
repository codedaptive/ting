// codechi:test zit
use crate::answer_key::AnswerKey;

#[test]
fn new_sets_tool_and_query() {
    let key = AnswerKey::new("scenarios", "sync/after-edit");
    assert_eq!(key.tool, "scenarios");
    assert_eq!(key.query, "sync/after-edit");
}
