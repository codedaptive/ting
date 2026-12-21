// codechi:test rit
mod integration {
    use super::super::index_test_support::{store_in, write};
    use super::super::{index_repo_with_memory, IndexOptions, IndexPhase};
    use crate::NoSearchSink;

    #[test]
    fn available_memory_selects_streamed_or_single_write_cold_builds() {
        for (memory, expected) in [(0, &[1, 2, 3][..]), (1 << 40, &[3][..])] {
            let (dir, store) = store_in("cold-build-memory");
            let root = dir.join("repo");
            for name in ["a", "b", "c"] {
                write(&root, &format!("{name}.rs"), &format!("pub fn {name}() {{}}\n"));
            }
            let options = IndexOptions {
                files_per_batch: 1,
                threads: 1,
                resolve: true,
                ..IndexOptions::default()
            };
            let mut writes = Vec::new();
            let result = index_repo_with_memory(
                &root,
                &store,
                &options,
                &mut NoSearchSink,
                &mut |p| {
                    if p.phase == IndexPhase::Storing && p.total > 0 && p.current > 0 {
                        writes.push(p.current);
                    }
                },
                None,
                memory,
            )
            .unwrap();
            assert!(result.success, "memory={memory}: {result:?}");
            assert_eq!(writes, expected, "memory={memory}");
        }
    }
}
