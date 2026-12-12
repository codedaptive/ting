// codechi:test rit
mod integration {
    use super::super::builder_test_support::default_key;
    #[test]
    fn zit_queues_a_seed_of_the_key_that_reads_the_source_and_counts_it_building() {
        use super::super::builder_test_support::idle_shared;
        use super::super::queue_seed::queue_seed;
        use crate::JobKind;
        use ::repo_state::git::temp_dir;

        let target = temp_dir("queue-seed-target");
        let source = temp_dir("queue-seed-source");
        let shared = idle_shared("queue-seed").0;
        let key = std::fs::canonicalize(&target).unwrap().to_string_lossy().into_owned();
        let mut state = shared.lock();
        let id = queue_seed(&shared, &mut state, &default_key(&key), &source).unwrap();
        let queue = state.queue.state();
        assert!(queue.running.is_empty());
        assert_eq!(queue.waiting.len(), 1);
        let job = &queue.waiting[0];
        assert_eq!(job.id, id);
        assert_eq!(job.kind, JobKind::Seed);
        assert_eq!(job.root, key);
        assert_eq!(job.also_roots, vec![std::fs::canonicalize(&source).unwrap().to_string_lossy().into_owned()]);
        assert!(job.paths.is_empty());
        assert!(state.building.contains(&default_key(&key)));
    }
}
