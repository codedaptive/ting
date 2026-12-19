// codechi:test zit
mod integration {
    use ::shared::{EdgeKind, Language, NodeKind};
    use crate::database::test_store::{seeded, writer};
    use crate::{CountReads, GraphCounts, Store};

    #[test]
    fn zit_counts_reports_each_table_and_pending_references() {
        let (_dir, store) = seeded("layer-counts");
        assert_eq!(<Store as CountReads>::counts(&store).unwrap(), GraphCounts { nodes: 3, edges: 4, files: 2, pending_references: 1 });
        let (_empty_dir, empty) = writer("layer-counts-empty");
        assert_eq!(<Store as CountReads>::counts(&empty).unwrap(), GraphCounts { nodes: 0, edges: 0, files: 0, pending_references: 0 });
    }

    #[test]
    fn zit_pending_references_count_through_count_reads() {
        let (_dir, store) = seeded("layer-pending");
        let (_empty_dir, empty) = writer("layer-pending-empty");
        for (reader, expected) in [(&store, 1), (&empty, 0)] {
            let pending = CountReads::pending_references_count(reader).unwrap();
            assert_eq!(pending, expected);
            assert_eq!(pending, reader.counts().unwrap().pending_references);
        }
    }

    #[test]
    fn zit_node_kind_counts_reports_nonzero_kinds() {
        let (_dir, store) = seeded("layer-node-counts");
        assert_eq!(<Store as CountReads>::node_kind_counts(&store).unwrap(), [(NodeKind::Function, 3)]);
        let (_empty_dir, empty) = writer("layer-node-counts-empty");
        assert!(<Store as CountReads>::node_kind_counts(&empty).unwrap().is_empty());
    }

    #[test]
    fn zit_edge_kind_counts_reports_nonzero_kinds() {
        let (_dir, store) = seeded("layer-edge-counts");
        let counts = <Store as CountReads>::edge_kind_counts(&store).unwrap();
        assert_eq!(counts.len(), 2);
        assert!(counts.contains(&(EdgeKind::Calls, 3)));
        assert!(counts.contains(&(EdgeKind::References, 1)));
        let (_empty_dir, empty) = writer("layer-edge-counts-empty");
        assert!(<Store as CountReads>::edge_kind_counts(&empty).unwrap().is_empty());
    }

    #[test]
    fn zit_file_language_counts_reports_nonzero_languages() {
        let (_dir, store) = seeded("layer-language-counts");
        assert_eq!(<Store as CountReads>::file_language_counts(&store).unwrap(), [(Language::Typescript, 2)]);
        let (_empty_dir, empty) = writer("layer-language-counts-empty");
        assert!(<Store as CountReads>::file_language_counts(&empty).unwrap().is_empty());
    }

    #[test]
    fn zit_parsed_file_counts_reports_languages_with_files() {
        let (_dir, store) = seeded("layer-parsed-counts");
        assert_eq!(<Store as CountReads>::parsed_file_counts(&store).unwrap(), [(Language::Typescript, 2, 2)]);
        let (_empty_dir, empty) = writer("layer-parsed-counts-empty");
        assert!(<Store as CountReads>::parsed_file_counts(&empty).unwrap().is_empty());
    }
}
