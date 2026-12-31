// codechi:test zit
use super::decode_meta::decode_meta;
use super::test_tables::TestTables;
use crate::KernelError;
use ::shared::Severity;

#[test]
fn reads_the_three_row_counts() {
    let mut t = TestTables::default();
    let a = t.plain_node(0, "a.ts", "file:a.ts");
    let b = t.plain_node(7, "f", "function:1");
    t.tables.push_node(&a);
    t.tables.push_node(&b);
    t.tables.push_edge(&t.plain_edge(0, 1, 0));
    let r = t.plain_ref(1, 1, "g");
    t.tables.push_ref(&r);
    let out = t.finish();
    let meta = decode_meta(&out.meta, &out.arena).unwrap();
    assert_eq!((meta.node_count, meta.edge_count, meta.ref_count), (2, 1, 1));
    assert!(meta.errors.is_empty());
}

#[test]
fn errors_json_decodes_into_extraction_errors() {
    let t = TestTables::default();
    let out = t.finish_with_errors(Some(r#"[{"message":"bad","line":3,"severity":"warning","code":"x"}]"#));
    let meta = decode_meta(&out.meta, &out.arena).unwrap();
    assert_eq!(meta.errors.len(), 1);
    assert_eq!(meta.errors[0].message, "bad");
    assert_eq!(meta.errors[0].line, Some(3));
    assert_eq!(meta.errors[0].severity, Severity::Warning);
    assert_eq!(meta.errors[0].code.as_deref(), Some("x"));
}

#[test]
fn malformed_errors_json_is_a_decode_error() {
    let out = TestTables::default().finish_with_errors(Some("[{"));
    assert!(matches!(decode_meta(&out.meta, &out.arena), Err(KernelError::Decode(_))));
}

#[test]
fn short_meta_is_a_decode_error() {
    assert!(matches!(decode_meta(&[2u8; 35], b""), Err(KernelError::Decode(_))));
}

#[test]
fn another_abi_version_is_a_decode_error_naming_both() {
    let mut out = TestTables::default().finish();
    out.meta[0] = 1;
    match decode_meta(&out.meta, &out.arena) {
        Err(KernelError::Decode(message)) => assert!(message.contains("ABI 1"), "{message}"),
        other => panic!("expected a decode error, got {other:?}"),
    }
}
