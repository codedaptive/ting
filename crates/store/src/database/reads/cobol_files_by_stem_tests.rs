// codechi:test rit
//! `Store::cobol_files_by_stem`: COBOL file nodes named `<stem>.<ext>`, ASCII case ignored, by file path.

mod integration {
    use ::shared::Language;
    use ::shared::Node;
    use ::shared::NodeKind;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::database::Store;
    use crate::database::StoreBatch;
    use crate::test_dir::TestDir;

    /// A node `id` named `name` at `path`, of `kind` and `language`.
    fn named(id: &str, name: &str, path: &str, kind: NodeKind, language: Language) -> Node {
        Node {
            kind,
            language,
            ..node(id, name, path, 1)
        }
    }

    fn cobol_file(id: &str, name: &str, path: &str) -> Node {
        named(id, name, path, NodeKind::File, Language::Cobol)
    }

    fn seeded(label: &str) -> (TestDir, Store) {
        let (dir, store) = writer(label);
        let nodes = [
            cobol_file("upper", "MEMBER.CBL", "src/MEMBER.CBL"),
            cobol_file("lower", "member.cpy", "copy/member.cpy"),
            cobol_file("mixed", "Member.Cpy", "lib/Member.Cpy"),
            // Same stem, wrong kind or language.
            named(
                "import",
                "member.cpy",
                "src/main.cbl",
                NodeKind::Import,
                Language::Cobol,
            ),
            named(
                "ts",
                "member.cpy",
                "web/member.cpy",
                NodeKind::File,
                Language::Typescript,
            ),
            // Other stems around the range: no extension, a longer stem, a `-` (sorts before `.`).
            cobol_file("bare", "member", "src/member"),
            cobol_file("longer", "memberx.cpy", "src/memberx.cpy"),
            cobol_file("dash", "member-a.cpy", "src/member-a.cpy"),
        ];
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                ..StoreBatch::default()
            })
            .expect("write");
        (dir, store)
    }

    fn ids(store: &Store, member: &str) -> Vec<String> {
        store
            .cobol_files_by_stem(member)
            .expect("read")
            .into_iter()
            .map(|n| n.id)
            .collect()
    }

    #[test]
    fn zit_finds_every_extension_and_case_of_the_stem_ordered_by_file_path() {
        let (_dir, store) = seeded("cobol-stem");
        assert_eq!(ids(&store, "member"), ["lower", "mixed", "upper"]);
    }

    #[test]
    fn zit_the_query_case_does_not_matter() {
        let (_dir, store) = seeded("cobol-stem-case");
        assert_eq!(ids(&store, "MeMbEr"), ids(&store, "member"));
    }

    #[test]
    fn zit_an_unknown_stem_finds_nothing() {
        let (_dir, store) = seeded("cobol-stem-none");
        assert!(ids(&store, "other").is_empty());
        assert!(ids(&store, "mem").is_empty());
    }
}
