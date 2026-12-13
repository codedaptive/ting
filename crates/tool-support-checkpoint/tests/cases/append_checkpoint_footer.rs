use ::server_core::protocol::{ToolContent, ToolResult};
use serde_json::{json, Map, Value};
use tool_support_checkpoint::{append_checkpoint_footer, AnswerCheckpoint, Dirty};

fn checkpoint() -> AnswerCheckpoint {
    AnswerCheckpoint {
        head: Some("4e076e80da2779acfb84086b17f6173b0df5568e".into()),
        dirty: Dirty::None,
        pending: Some(0),
        fresh: true,
        waited_ms: 0,
        timed_out: false,
        sync_error: None,
    }
}

fn args(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

#[test]
fn requested_checkpoint_appends_only_to_first_text_item() {
    let input = ToolResult {
        content: vec![
            ToolContent { kind: "text".into(), text: "old".into() },
            ToolContent { kind: "text".into(), text: "second".into() },
        ],
        is_error: false,
    };
    let result = append_checkpoint_footer(input, &args(json!({"checkpoint":true})), None, checkpoint);
    assert_eq!(result, ToolResult { content: vec![ToolContent { kind: "text".into(), text: "old\n\nCheckpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes".into() }, ToolContent { kind: "text".into(), text: "second".into() }], is_error: false });
}

#[test]
fn fresh_checkpoint_appends_without_checkpoint_argument_or_read() {
    let result = append_checkpoint_footer(ToolResult::text("old"), &args(json!({})), Some(checkpoint()), || {
        panic!("must not read")
    });
    assert_eq!(
        result,
        ToolResult::text(
            "old\n\nCheckpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes"
        )
    );
}

#[test]
fn error_result_with_fresh_checkpoint_is_unchanged() {
    let input = ToolResult { is_error: true, ..ToolResult::text("error") };
    assert_eq!(
        append_checkpoint_footer(input.clone(), &args(json!({})), Some(checkpoint()), || panic!("must not read")),
        input
    );
}

fn unchanged(input: ToolResult, arguments: Value) {
    assert_eq!(append_checkpoint_footer(input.clone(), &args(arguments), None, || panic!("must not read")), input);
}

#[test]
fn only_an_explicit_checkpoint_on_a_successful_text_result_reads_state() {
    for args in [
        json!({}),
        json!({"checkpoint":false}),
        json!({"checkpoint":"true"}),
        json!({"checkpoint":1}),
        json!({"fresh":true}),
    ] {
        unchanged(ToolResult::text("old"), args);
    }
    for input in [
        ToolResult { is_error: true, ..ToolResult::text("error") },
        ToolResult { content: vec![], is_error: false },
        ToolResult { content: vec![ToolContent { kind: "image".into(), text: "old".into() }], is_error: false },
    ] {
        unchanged(input, json!({"checkpoint":true}));
    }
}
