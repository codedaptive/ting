use crate::answer_key::AnswerKey;

fn displays_as_tool_slash_query() {
    let key = AnswerKey::new("callers", "insert-entry");
    assert_eq!(key.to_string(), "callers/insert-entry");
}

case_table! {
    displays_as_tool_slash_query,
}
