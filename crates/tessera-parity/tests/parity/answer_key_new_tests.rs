use crate::answer_key::AnswerKey;

fn new_sets_tool_and_query() {
    let key = AnswerKey::new("scenarios", "sync/after-edit");
    assert_eq!(key.tool, "scenarios");
    assert_eq!(key.query, "sync/after-edit");
}

case_table! {
    new_sets_tool_and_query,
}
