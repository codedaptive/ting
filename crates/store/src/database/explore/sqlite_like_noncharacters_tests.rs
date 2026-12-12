// codechi:test zit
//! SQLite 3.54.1's LIKE matches U+FFFE and U+FFFF as themselves, not as U+FFFD; the accelerator agrees with it.

mod integration {
    use ::shared::NodeKind;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::NameSubstringOptions;
    use crate::Store;
    use crate::StoreBatch;

    #[test]
    fn zit_substring_index_sqlite_noncharacters_match_the_native_reader_and_writer_answers() {
        let cases: [(bool, [(&str, usize); 4]); 2] = [
            (true, [("\u{fffd}", 1), ("\u{fffe}", 1), ("\u{ffff}", 1), ("a_b", 3)]),
            (false, [("\u{fffd}", 1), ("\u{fffe}", 0), ("\u{ffff}", 0), ("a_b", 1)]),
        ];
        for (affected_names, words) in cases {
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
            for (word, count) in words {
                for exclude_prefix in [false, true] {
                    let options = NameSubstringOptions {
                        kinds: vec![NodeKind::Function],
                        limit: -1,
                        exclude_prefix,
                        ..Default::default()
                    };
                    let case = format!(
                        "affected_names={affected_names} word={word:?} exclude_prefix={exclude_prefix}"
                    );
                    let expected = writer.nodes_by_name_substring(word, &options).unwrap();
                    if !exclude_prefix {
                        assert_eq!(expected.len(), count, "{case}");
                    }
                    assert_eq!(
                        reader.nodes_by_name_substring(word, &options).unwrap(),
                        expected,
                        "{case}"
                    );
                }
            }
        }
    }
}
