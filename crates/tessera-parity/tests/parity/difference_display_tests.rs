use crate::answer_key::AnswerKey;
use crate::difference::Difference;

fn a_differing_answer_names_tool_query_line_and_both_texts() {
    let d = Difference::Differs {
        key: AnswerKey::new("node", "mcp-client"),
        line: 3,
        left: "  struct McpClient".into(),
        right: "  class McpClient".into(),
    };
    assert_eq!(
        d.to_string(),
        "DIFFERS node/mcp-client line 3\n  left:  \"  struct McpClient\"\n  right: \"  class McpClient\""
    );
}

fn a_missing_answer_says_which_side_lacks_it() {
    let left = Difference::MissingLeft {
        key: AnswerKey::new("grep", "fixed"),
    };
    let right = Difference::MissingRight {
        key: AnswerKey::new("grep", "fixed"),
    };
    assert_eq!(
        left.to_string(),
        "MISSING-LEFT grep/fixed (only the right set answers it)"
    );
    assert_eq!(
        right.to_string(),
        "MISSING-RIGHT grep/fixed (only the left set answers it)"
    );
}

case_table! {
    a_differing_answer_names_tool_query_line_and_both_texts,
    a_missing_answer_says_which_side_lacks_it,
}
