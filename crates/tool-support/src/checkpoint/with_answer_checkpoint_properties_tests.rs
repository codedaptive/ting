// codechi:test zut
use super::with_answer_checkpoint_properties;
use serde_json::json;

#[test]
fn appends_properties_in_order_and_preserves_the_definition() {
    let input = json!({"name":"sample", "description":"unchanged", "inputSchema": {"type":"object", "properties":{"z":{"type":"string"},"a":{"type":"number"}}, "required":["z"]}, "annotations":{"readOnlyHint":true}});
    let result = with_answer_checkpoint_properties(input);
    assert_eq!(
        result,
        json!({"name":"sample", "description":"unchanged", "inputSchema": {"type":"object", "properties":{"z":{"type":"string"},"a":{"type":"number"},"fresh":{"type":"boolean","description":"Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line."},"checkpoint":{"type":"boolean","description":"End the answer with a Checkpoint line (git HEAD, hash of uncommitted changes, files the index has not caught up with) without waiting."}}, "required":["z"]}, "annotations":{"readOnlyHint":true}})
    );
    assert_eq!(
        result["inputSchema"]["properties"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["z", "a", "fresh", "checkpoint"]
    );
}

#[test]
fn creates_missing_properties() {
    let result = with_answer_checkpoint_properties(
        json!({"name":"sample","inputSchema":{"type":"object","required":[]}}),
    );
    assert_eq!(
        result,
        json!({"name":"sample","inputSchema":{"type":"object","required":[],"properties":{"fresh":{"type":"boolean","description":"Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line."},"checkpoint":{"type":"boolean","description":"End the answer with a Checkpoint line (git HEAD, hash of uncommitted changes, files the index has not caught up with) without waiting."}}}})
    );
    assert_eq!(
        result["inputSchema"]["properties"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["fresh", "checkpoint"]
    );
}
