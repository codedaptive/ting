use crate::{write_tool_answer, Answered};
use ::server_core::protocol::{AnswerKind, ToolContent, ToolResult};

#[test]
fn write_tool_answer_joins_text_and_copies_kind() {
    for kind in [AnswerKind::Answer, AnswerKind::StaleLayerGuidance] {
        let answer = ToolResult {
            content: vec![
                ToolContent { kind: "text".into(), text: "a".into() },
                ToolContent { kind: "text".into(), text: "b".into() },
            ],
            is_error: false,
            kind,
        };
        let mut out = Vec::new();
        assert_eq!(write_tool_answer(answer, &mut out), Ok(Answered { exit_code: 0, kind }), "{kind:?}");
        assert_eq!(out, b"ab\n", "{kind:?}");
    }
}
