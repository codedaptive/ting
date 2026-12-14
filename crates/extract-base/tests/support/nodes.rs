use crate::test_tables::TestTables;
use ::kernel::buffers::FLAG_IS_ABSTRACT;
use ::kernel::buffers::FLAG_IS_ASYNC;
use ::kernel::buffers::FLAG_IS_EXPORTED;
use ::kernel::buffers::FLAG_IS_STATIC;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::Visibility;
use extract_base::KernelError;
use extract_base::decode::decode_tables;

fn decode_only(t: TestTables) -> Result<Node, KernelError> {
    let out = t.finish();
    Ok(decode_tables(&out, "src/a.ts", Language::Typescript)?.nodes.remove(0))
}

#[test]
fn node_rows_fill_required_and_present_optional_fields() {
    let mut t = TestTables::default();
    let row = t.plain_node(7, "run", "function:abc");
    t.tables.push_node(&row);
    let node = decode_only(t).unwrap();
    assert_eq!(node.id, "function:abc");
    assert_eq!(node.kind, NodeKind::Function);
    assert_eq!(node.name, "run");
    assert_eq!(node.qualified_name, "q::run");
    assert_eq!(node.file_path, "src/a.ts");
    assert_eq!(node.language, Language::Typescript);
    assert_eq!(
        (node.start_line, node.end_line, node.start_column, node.end_column),
        (1, 2, 0, 1)
    );
    assert_eq!(node.docstring, None);
    assert_eq!(node.signature, None);
    assert_eq!(node.visibility, None);
    assert_eq!(
        (node.is_exported, node.is_async, node.is_static, node.is_abstract),
        (None, None, None, None)
    );
    assert_eq!(node.decorators, None);
    assert_eq!(node.type_parameters, None);
    assert_eq!(node.return_type, None);

    let mut t = TestTables::default();
    let mut row = t.plain_node(8, "go", "method:1");
    row.visibility = 3;
    row.flags.set(FLAG_IS_EXPORTED, true);
    row.flags.set(FLAG_IS_ASYNC, false);
    row.flags.set(FLAG_IS_STATIC, true);
    row.flags.set(FLAG_IS_ABSTRACT, false);
    row.docstring = t.arena.put("Runs it.");
    row.signature = t.arena.put("go(a: number): void");
    row.decorators = t.arena.put("@A\0@B");
    row.type_parameters = t.arena.put("T");
    row.return_type = t.arena.put("Foo");
    t.tables.push_node(&row);
    let node = decode_only(t).unwrap();
    assert_eq!(node.kind, NodeKind::Method);
    assert_eq!(node.visibility, Some(Visibility::Protected));
    assert_eq!(
        (node.is_exported, node.is_async, node.is_static, node.is_abstract),
        (Some(true), Some(false), Some(true), Some(false))
    );
    assert_eq!(node.docstring.as_deref(), Some("Runs it."));
    assert_eq!(node.signature.as_deref(), Some("go(a: number): void"));
    assert_eq!(node.decorators, Some(vec!["@A".to_string(), "@B".to_string()]));
    assert_eq!(node.type_parameters, Some(vec!["T".to_string()]));
    assert_eq!(node.return_type.as_deref(), Some("Foo"));

    let mut t = TestTables::default();
    let mut row = t.plain_node(7, "f", "function:1");
    row.signature = t.arena.put("old");
    row.extra_json = t.arena.put(r#"{"isExported":true,"signature":"f()"}"#);
    t.tables.push_node(&row);
    let node = decode_only(t).unwrap();
    assert_eq!(node.is_exported, Some(true));
    assert_eq!(node.signature.as_deref(), Some("f()"));
}

#[test]
fn visibility_bytes_follow_the_layout_table() {
    let expected = [
        None,
        Some(Visibility::Public),
        Some(Visibility::Private),
        Some(Visibility::Protected),
        Some(Visibility::Internal),
        None,
    ];
    for (byte, want) in expected.into_iter().enumerate() {
        let mut t = TestTables::default();
        let mut row = t.plain_node(2, "C", "class:1");
        row.visibility = byte as u8;
        t.tables.push_node(&row);
        assert_eq!(decode_only(t).unwrap().visibility, want, "visibility byte {byte}");
    }
}

#[test]
fn invalid_kinds_and_absent_required_strings_fail_decoding() {
    let mut t = TestTables::default();
    let row = t.plain_node(23, "x", "x:1");
    t.tables.push_node(&row);
    assert!(matches!(decode_only(t), Err(KernelError::Decode(_))));

    for field in ["id", "name", "qualified"] {
        let mut t = TestTables::default();
        let mut row = t.plain_node(7, "f", "function:1");
        let slot = match field {
            "id" => &mut row.id,
            "name" => &mut row.name,
            _ => &mut row.qualified_name,
        };
        *slot = kernel::buffers::NONE_STR;
        t.tables.push_node(&row);
        assert!(matches!(decode_only(t), Err(KernelError::Decode(_))));
    }
}
