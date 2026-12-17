// codechi:test zit
//! SQLite LIKE folds U+FFFE/U+FFFF to U+FFFD; the accelerator must leave affected names and patterns to SQL.

mod integration {
    use ::shared::NodeKind;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::NameSubstringOptions;
    use crate::Store;
    use crate::StoreBatch;

    #[test]
    fn zit_substring_index_sqlite_noncharacters_match_the_native_reader_and_writer_answers() {
        for affected_names in [true, false] {
            let (_dir, writer) = writer("substring-noncharacters");
            let mut nodes = vec![node("replacement", "a\u{fffd}b", "a.ts", 1)];
            if affected_names {
                nodes.push(node("fffe", "a\u{fffe}b", "a.ts", 2));
                nodes.push(node("ffff", "a\u{ffff}b", "a.ts", 3));
            }
            writer
                .write_batch(&StoreBatch {
                    nodes: &nodes,
                    ..Default::default()
                })
                .unwrap();
            let reader = Store::open_reader(writer.path()).unwrap();
            for word in ["\u{fffd}", "\u{fffe}", "\u{ffff}", "a_b"] {
                for exclude_prefix in [false, true] {
                    let options = NameSubstringOptions {
                        kinds: vec![NodeKind::Function],
                        limit: -1,
                        exclude_prefix,
                        ..Default::default()
                    };
                    let expected = writer.nodes_by_name_substring(word, &options).unwrap();
                    if !exclude_prefix {
                        assert_eq!(expected.len(), if affected_names { 3 } else { 1 });
                    }
                    assert_eq!(
                        reader.nodes_by_name_substring(word, &options).unwrap(),
                        expected,
                        "affected_names={affected_names} word={word:?} exclude_prefix={exclude_prefix}"
                    );
                }
            }
        }
    }
}
