use crate::test_tables::TestTables;
use extract_base_control::KernelError;
use extract_base_decode::decode_tables;
use kernel::buffers::{EmitOut, KERNEL_ABI_VERSION, NONE};
use shared::Language;

fn rejected(out: EmitOut) -> String {
    match decode_tables(&out, "x.ts", Language::Typescript) {
        Err(KernelError::Decode(message)) => message,
        other => panic!("expected a decode error, got {other:?}"),
    }
}

#[test]
fn refuses_short_meta_and_reports_both_abi_versions() {
    let mut out = TestTables::default().finish();
    out.meta.truncate(35);
    assert!(rejected(out).contains("too short"));
    let mut out = TestTables::default().finish();
    out.meta[0] = 1;
    let message = rejected(out);
    assert!(message.contains("ABI 1") && message.contains(&format!("expected {KERNEL_ABI_VERSION}")));
}

#[test]
fn rejects_bad_error_json_and_out_of_range_slices() {
    rejected(TestTables::default().finish_with_errors(Some("[{")));
    let mut out = TestTables::default().finish_with_errors(Some("[]"));
    out.arena.clear();
    rejected(out);
    let mut t = TestTables::default();
    let node = t.plain_node(7, "abc", "id");
    t.tables.push_node(&node);
    let mut out = t.finish();
    out.arena.pop();
    rejected(out);
}

#[test]
fn extra_json_must_be_an_object_with_valid_field_types() {
    for json in ["{", "[1]", r#"{"startLine":"x"}"#] {
        let mut t = TestTables::default();
        let mut node = t.plain_node(7, "abc", "id");
        node.extra_json = t.arena.put(json);
        t.tables.push_node(&node);
        rejected(t.finish());
    }
}

#[test]
fn present_empty_lists_and_invalid_utf8_follow_the_buffer_decoder() {
    let mut t = TestTables::default();
    let mut row = t.plain_node(7, "abc", "id");
    row.decorators = t.arena.put("");
    t.tables.push_node(&row);
    let mut out = t.finish();
    out.arena[1] = 0xff;
    let result = decode_tables(&out, "x.ts", Language::Typescript).unwrap();
    assert_eq!(result.nodes[0].name, "a�c");
    assert_eq!(result.nodes[0].decorators.as_deref().unwrap(), [""]);
}

#[test]
fn an_external_endpoint_needs_an_id() {
    let mut t = TestTables::default();
    let edge = t.plain_edge(NONE, NONE, 1);
    t.tables.push_edge(&edge);
    assert!(rejected(t.finish()).contains("neither a node row nor an id"));
}
