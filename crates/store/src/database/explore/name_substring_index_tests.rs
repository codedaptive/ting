// codechi:test zit
//! Discriminating accelerator tests: absent words must not repeat the native full-row LIKE scan.

mod integration {
    use super::super::record_reads::record_reads;
    use ::shared::NodeKind;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::NameSubstringOptions;
    use crate::Store;
    use crate::StoreBatch;

    #[test]
    fn zit_substring_index_reads_names_once_and_reuses_them_across_words_and_kind_shapes() {
        let (_dir, writer) = writer("substring-index-reuse");
        writer
            .write_batch(&StoreBatch {
                nodes: &[node("a", "ItemLoader", "a.ts", 1)],
                ..Default::default()
            })
            .unwrap();
        let reader = Store::open_reader(writer.path()).unwrap();
        let reads = record_reads(&reader);
        for kinds in [
            vec![NodeKind::Function],
            vec![NodeKind::Method, NodeKind::Function],
        ] {
            for word in ["missingword", "nohit", "absent", "notfound"] {
                assert!(reader
                    .nodes_by_name_substring(
                        word,
                        &NameSubstringOptions {
                            kinds: kinds.clone(),
                            ..Default::default()
                        }
                    )
                    .unwrap()
                    .is_empty());
            }
        }
        let reads = reads.lock().unwrap();
        assert_eq!(
            reads
                .iter()
                .filter(|(table, columns)| table == "nodes" && columns.is_empty())
                .count(),
            0,
            "eligible absent words must not issue repeated full-row LIKE scans"
        );
        assert_eq!(
            reads
                .iter()
                .filter(|(table, columns)| table == "nodes" && columns.iter().any(|c| c == "name"))
                .count(),
            1,
            "all supported names are loaded exactly once, not once per word or kind shape"
        );
    }
}
