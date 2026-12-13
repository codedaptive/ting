use crate::answer_key::AnswerKey;

fn orders_by_tool_then_query() {
    let mut keys = vec![
        AnswerKey {
            tool: "query".into(),
            query: "a".into(),
        },
        AnswerKey {
            tool: "callers".into(),
            query: "z".into(),
        },
        AnswerKey {
            tool: "callers".into(),
            query: "b".into(),
        },
    ];
    keys.sort();
    let shown: Vec<(&str, &str)> = keys
        .iter()
        .map(|k| (k.tool.as_str(), k.query.as_str()))
        .collect();
    assert_eq!(shown, [("callers", "b"), ("callers", "z"), ("query", "a")]);
}

case_table! {
    orders_by_tool_then_query,
}
