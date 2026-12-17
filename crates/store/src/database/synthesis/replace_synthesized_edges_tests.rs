// codechi:test rit
mod integration {
    use ::shared::{Edge, EdgeKind};
    use serde_json::json;

    use crate::database::test_store::{edge, seeded, writer};
    use crate::database::{Store, StoreBatch, StoreError};

    fn marked(source: &str, target: &str, line: u32, metadata: serde_json::Value) -> Edge {
        let mut value = edge(source, target, EdgeKind::Calls, Some(line));
        value.metadata = Some(metadata.as_object().unwrap().clone());
        value
    }

    #[test]
    fn zit_synthesis_replace_deletes_only_top_level_non_null_synthesized_edges() {
        let (_dir, store) = writer("synthesis-delete");
        let edges = [
            marked("s", "string", 1, json!({"synthesizedBy":"interface-impl"})),
            marked("s", "false", 2, json!({"synthesizedBy":false})),
            marked("s", "null", 3, json!({"synthesizedBy":null})),
            marked("s", "nested", 4, json!({"other":{"synthesizedBy":"x"}})),
            edge("s", "none", EdgeKind::Calls, Some(5)),
            marked("s", "resolved", 6, json!({"resolved":true})),
        ];
        store.write_batch(&StoreBatch { edges: &edges, ..StoreBatch::default() }).unwrap();
        let report = store.replace_synthesized_edges(&[], &[]).unwrap();
        assert_eq!(report.removed_edges, 2);
        let remaining = store.edges_out("s", &[]).unwrap();
        assert_eq!(remaining.iter().map(|e| e.target.as_str()).collect::<Vec<_>>(),
            ["nested", "none", "null", "resolved"]);
        assert_eq!(remaining[0].metadata, edges[3].metadata);
        assert_eq!(remaining[2].metadata, edges[2].metadata);
        assert_eq!(remaining[3].metadata, edges[5].metadata);
    }

    #[test]
    fn zit_synthesis_replace_recognizes_zero_and_object_but_not_invalid_json() {
        let (dir, store) = writer("synthesis-json");
        let edges = [
            marked("s", "zero", 1, json!({"synthesizedBy":0})),
            marked("s", "object", 2, json!({"synthesizedBy":{}})),
            edge("s", "invalid", EdgeKind::Calls, Some(3)),
        ];
        store.write_batch(&StoreBatch { edges: &edges, ..StoreBatch::default() }).unwrap();
        let raw = rusqlite::Connection::open(dir.join(".ccting/ccting.db")).unwrap();
        raw.execute("UPDATE edges SET metadata = '{\"synthesizedBy\":\"x\"' WHERE target = 'invalid'", []).unwrap();
        drop(raw);
        assert_eq!(store.replace_synthesized_edges(&[], &[]).unwrap().removed_edges, 2);
        let remaining = store.edges_out("s", &[]).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].target, "invalid");
    }

    #[test]
    fn zit_synthesis_replace_inserts_new_edges_and_keeps_duplicate_original() {
        let (_dir, store) = writer("synthesis-insert");
        let kept = marked("s", "kept", 1, json!({"old":"value"}));
        store.write_batch(&StoreBatch { edges: std::slice::from_ref(&kept), ..StoreBatch::default() }).unwrap();
        let duplicate = marked("s", "kept", 1, json!({"synthesizedBy":"new"}));
        let first = marked("s", "new1", 2, json!({"synthesizedBy":"new"}));
        let second = marked("s", "new2", 3, json!({"synthesizedBy":"new"}));
        let report = store.replace_synthesized_edges(&[duplicate, first.clone(), second.clone()], &[]).unwrap();
        assert_eq!(report.inserted_edges, 2);
        assert_eq!(report.duplicate_edges, 1);
        assert_eq!(store.edges_out("s", &[]).unwrap(), [kept, first, second]);
    }

    #[test]
    fn zit_synthesis_replace_rewrites_only_indexed_unique_inputs() {
        let (_dir, store) = seeded("synthesis-input-rewrite");
        let report = store.replace_synthesized_edges(&[], &["a.ts", "b.ts", "pkg/dir", "a.ts"]).unwrap();
        assert_eq!(report.inputs, 2);
        assert!(store.was_synthesis_input("a.ts").unwrap());
        assert!(store.was_synthesis_input("b.ts").unwrap());
        assert!(!store.was_synthesis_input("pkg/dir").unwrap());
        store.replace_synthesized_edges(&[], &["b.ts"]).unwrap();
        assert!(!store.was_synthesis_input("a.ts").unwrap());
        assert!(store.was_synthesis_input("b.ts").unwrap());
    }

    #[test]
    fn zit_synthesis_replace_rolls_back_edges_inputs_and_revision_on_failure() {
        let (dir, store) = seeded("synthesis-rollback");
        let old = marked("s", "old", 1, json!({"synthesizedBy":"old"}));
        let new = marked("s", "new", 2, json!({"synthesizedBy":"new"}));
        store.replace_synthesized_edges(std::slice::from_ref(&old), &["a.ts"]).unwrap();
        let before = store.revision().unwrap();
        let raw = rusqlite::Connection::open(dir.join(".ccting/ccting.db")).unwrap();
        raw.execute_batch("CREATE TRIGGER fail_inputs BEFORE INSERT ON synthesis_inputs BEGIN SELECT RAISE(ABORT, 'injected'); END;").unwrap();
        drop(raw);
        assert!(store.replace_synthesized_edges(&[new], &["b.ts"]).is_err());
        assert_eq!(store.edges_out("s", &[]).unwrap(), [old]);
        assert!(store.was_synthesis_input("a.ts").unwrap());
        assert!(!store.was_synthesis_input("b.ts").unwrap());
        assert_eq!(store.revision().unwrap(), before);
    }

    #[test]
    fn zit_synthesis_replace_advances_revision_even_when_empty() {
        let (_dir, store) = writer("synthesis-revision");
        let before = store.revision().unwrap();
        store.replace_synthesized_edges(&[], &[]).unwrap();
        let after_empty = store.revision().unwrap();
        assert!(after_empty > before);
        let new = marked("s", "t", 1, json!({"synthesizedBy":"x"}));
        store.replace_synthesized_edges(&[new], &[]).unwrap();
        assert!(store.revision().unwrap() > after_empty);
    }

    #[test]
    fn zit_synthesis_replace_moves_the_content_revision_only_when_edges_change() {
        let (_dir, store) = writer("synthesis-content-revision");
        let c0 = store.content_revision().unwrap();
        let revision = store.revision().unwrap();
        store.replace_synthesized_edges(&[], &[]).unwrap();
        assert_eq!(store.content_revision().unwrap(), c0);
        assert!(store.revision().unwrap() > revision);

        let synthesized = marked("s", "new", 1, json!({"synthesizedBy":"test"}));
        store.replace_synthesized_edges(&[synthesized], &[]).unwrap();
        let c1 = store.content_revision().unwrap();
        assert!(c1 > c0);

        store.replace_synthesized_edges(&[], &[]).unwrap();
        assert!(store.content_revision().unwrap() > c1);
        let original = edge("s", "kept", EdgeKind::Calls, Some(2));
        store.write_batch(&StoreBatch { edges: &[original], ..StoreBatch::default() }).unwrap();
        let c2 = store.content_revision().unwrap();
        let duplicate = marked("s", "kept", 2, json!({"synthesizedBy":"test"}));
        let report = store.replace_synthesized_edges(&[duplicate], &[]).unwrap();
        assert_eq!(report.removed_edges, 0);
        assert_eq!(report.duplicate_edges, 1);
        assert_eq!(store.content_revision().unwrap(), c2);
    }

    #[test]
    fn zit_synthesis_replace_refuses_a_reader() {
        let (dir, _writer) = writer("synthesis-readonly");
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        assert!(matches!(reader.replace_synthesized_edges(&[], &[]), Err(StoreError::ReadOnly)));
    }

    #[test]
    fn zit_synthesis_input_is_removed_when_its_file_is_deleted() {
        let (_dir, store) = seeded("synthesis-input-cascade");
        store.replace_synthesized_edges(&[], &["a.ts", "b.ts"]).unwrap();
        store.delete_file_rows("a.ts").unwrap();
        assert!(!store.was_synthesis_input("a.ts").unwrap());
        assert!(store.was_synthesis_input("b.ts").unwrap());
    }
}
