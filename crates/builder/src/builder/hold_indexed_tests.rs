// codechi:test rit
mod integration {
    use std::time::Duration;

    use super::super::builder_test_support::idle_shared_with;
    use super::super::hold_indexed::hold_indexed;
    use super::super::hold_key::HoldKey;
    use super::super::EnsureOutcome;
    use crate::registry::child_branch;
    use crate::JobKind;
    use ::repo_state::git::temp_dir;

    #[test]
    fn hold_indexed_reports_building_until_a_layer_is_built() {
        let ready = |root| EnsureOutcome::Ready { root };
        let building = |root| EnsureOutcome::Building { root };
        let rows: [(&str, bool, bool, bool, fn(String) -> EnsureOutcome, usize); 4] = [
            ("free", false, false, false, ready, 1),
            ("building", true, false, false, building, 0),
            ("layer-new", false, true, false, building, 1),
            ("layer-failed", false, true, true, building, 0),
        ];
        let mut failed = Vec::new();
        for (name, busy, layered, closed, answer, opens) in rows {
            let root = temp_dir(&format!("hold-indexed-{name}"));
            let shared = idle_shared_with(&format!("hold-indexed-{name}"), |options| {
                options.timing.open_wait = Duration::ZERO
            })
            .0;
            let key = HoldKey::of(&root, layered.then_some(".layer"));
            if layered {
                child_branch(&root);
            }
            if busy {
                shared.lock().building.insert(key.clone());
            }
            if closed {
                shared.lock().queue.close();
            }
            let want = answer(key.root.clone());
            let got = hold_indexed(&shared, &root, key);
            let queued = shared.lock().queue.state().waiting.iter().filter(|job| job.kind == JobKind::Open).count();
            if (&got, queued) != (&want, opens) {
                failed.push(format!("{name}: expected {want:?} with {opens} open, got {got:?} with {queued}"));
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }
}
