// codechi:test rit
mod integration {
    use super::super::builder_test_support::default_key;
    use std::time::Duration;

    use super::super::builder_test_support::idle_shared_with;
    use super::super::hold_indexed::hold_indexed;
    use super::super::root_key::root_key;
    use super::super::EnsureOutcome;
    use crate::JobKind;
    use ::repo_state::git::temp_dir;

    // 4fdda779 builder/service.ts:173-177: a rebuild answers building with nothing opened; every other outcome of the
    // hold answers ready. The open wait is zero, so a hold whose open is still queued answers at once.
    #[test]
    fn hold_indexed_answers_building_while_the_root_is_built_here_else_ready() {
        // (row, the root's key in `building`, the answer for the key, `open` jobs queued)
        let rows: [(&str, bool, fn(String) -> EnsureOutcome, usize); 2] = [
            ("free", false, |root| EnsureOutcome::Ready { root }, 1),
            ("building", true, |root| EnsureOutcome::Building { root }, 0),
        ];
        let mut failed = Vec::new();
        for (name, building, answer, opens) in rows {
            let root = temp_dir(&format!("hold-indexed-{name}"));
            let shared = idle_shared_with(&format!("hold-indexed-{name}"), |options| {
                options.timing.open_wait = Duration::ZERO
            })
            .0;
            let key = root_key(&root);
            if building {
                shared.lock().building.insert(default_key(&key));
            }
            let want = answer(key.clone());
            let got = hold_indexed(&shared, &root, default_key(&key));
            let queued = shared.lock().queue.state().waiting.iter().filter(|job| job.kind == JobKind::Open).count();
            if (&got, queued) != (&want, opens) {
                failed.push(format!("{name}: expected {want:?} with {opens} open, got {got:?} with {queued}"));
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }
}
