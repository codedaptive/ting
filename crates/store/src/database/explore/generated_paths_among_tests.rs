// codechi:test zit
//! Bounded generated-flag probes deduplicate candidates, chunk at 500, and do not read unrelated paths.

mod integration {
    use super::super::add_file::add_file;
    use super::super::record_reads::record_reads;
    use crate::database::test_store::writer;

    #[test]
    fn zit_generated_paths_among_chunks_deduplicates_and_returns_only_index_flags() {
        let (_dir, store) = writer("generated-probe");
        add_file(&store, "plain.ts", 1, true);
        add_file(&store, "other.ts", 1, true);
        add_file(&store, "api/rpc.pb.go", 1, false);
        let mut paths: Vec<_> = (0..501).map(|i| format!("absent/{i}.ts")).collect();
        paths.extend(["plain.ts".into(), "plain.ts".into(), "api/rpc.pb.go".into()]);
        let refs: Vec<_> = paths.iter().map(String::as_str).collect();
        let reads = record_reads(&store);
        assert_eq!(
            store
                .generated_paths_among(&refs)
                .unwrap()
                .into_iter()
                .collect::<Vec<_>>(),
            ["plain.ts"]
        );
        assert_eq!(
            reads
                .lock()
                .unwrap()
                .iter()
                .filter(|(t, c)| t == "files" && c == &["path"])
                .count(),
            2
        );
        reads.lock().unwrap().clear();
        assert!(store.generated_paths_among(&[]).unwrap().is_empty());
        assert!(reads.lock().unwrap().is_empty());
    }
}
