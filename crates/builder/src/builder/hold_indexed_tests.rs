// codechi:test rit
mod integration {
    use std::time::Duration;

    use super::super::builder_test_support::idle_shared_with;
    use super::super::hold_indexed::hold_indexed;
    use super::super::hold_key::HoldKey;
    use crate::registry::{register_project, ProjectKind, RegisterOptions};
    use ::store::location::database_path_in;
    use super::super::EnsureOutcome;
    use crate::JobKind;
    use ::repo_state::git::temp_dir;

    #[test]
    fn hold_indexed_reports_building_until_an_overlay_has_a_readable_layer() {
        let ready = |root| EnsureOutcome::Ready { root };
        let building = |root| EnsureOutcome::Building { root };
        let rows: [(&str, bool, bool, bool, bool, fn(String) -> EnsureOutcome, usize); 5] = [
            ("free", false, false, false, false, ready, 1),
            ("building", true, false, false, false, building, 0),
            ("overlay-new", false, true, false, false, building, 1),
            ("overlay-catch-up", false, true, true, false, ready, 1),
            ("overlay-failed", false, true, true, true, building, 0),
        ];
        let mut failed = Vec::new();
        for (name, busy, overlay, file, closed, answer, opens) in rows {
            let root = temp_dir(&format!("hold-indexed-{name}"));
            let shared = idle_shared_with(&format!("hold-indexed-{name}"), |options| {
                options.timing.open_wait = Duration::ZERO
            })
            .0;
            let key = HoldKey::of(&root, overlay.then_some(".layer"));
            let base = temp_dir(&format!("hold-indexed-base-{name}"));
            if overlay {
                let opts = RegisterOptions {
                    kind: Some(ProjectKind::Overlay),
                    base: Some(base.to_string_lossy().into_owned()),
                    ..RegisterOptions::default()
                };
                register_project(&shared.options.state_dir, &root, &opts).unwrap();
            }
            if name == "overlay-catch-up" {
                let store = ::store::Store::open_writer(&database_path_in(&base, key.folder.as_deref())).unwrap();
                let layer = ::store::LayeredStore::create(&database_path_in(&root, key.folder.as_deref()), Box::new(store)).unwrap();
                layer.finish_index_job(&Default::default(), &[], 1).unwrap();
            } else if file {
                let db = database_path_in(&root, key.folder.as_deref());
                std::fs::create_dir_all(db.parent().unwrap()).unwrap();
                std::fs::File::create(db).unwrap();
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
