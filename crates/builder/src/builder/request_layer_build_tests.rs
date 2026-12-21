// codechi:test zit
mod integration {
    use super::super::builder_test_support::{default_key, idle_shared};
    use super::super::hold::Hold;
    use super::super::hold_phase::HoldPhase;
    use super::super::request_layer_build::request_layer_build;
    use crate::JobKind;

    #[test]
    fn request_layer_build_replaces_or_defers_one_open() {
        use HoldPhase::{Failed, Held, Opening};
        for (name, phase, expected, owed, count) in [
            ("absent", None, Some(Opening), false, 1),
            ("waiting", Some(Opening), Some(Opening), false, 1),
            ("failed", Some(Failed("old".into())), Some(Opening), false, 1),
            ("held", Some(Held), Some(Held), true, 1),
            ("closing", Some(Held), Some(Held), true, 0),
            ("stopping", None, None, false, 0),
            ("closed", None, None, false, 0),
        ] {
            let (shared, _recorded) = idle_shared(name);
            let mut state = shared.lock();
            let key = default_key("/r");
            if let Some(phase) = phase {
                state.holds.insert(key.clone(), Hold { phase, closed: name == "closing", ..Hold::opening(0) });
            }
            if name == "waiting" {
                state.queue.enqueue(JobKind::Open, "/r", None, &[]).unwrap();
            }
            if name == "closed" {
                state.queue.close();
            }
            state.stopping = name == "stopping";
            let answer = request_layer_build(&mut state, &key);
            assert_eq!(answer.is_err(), matches!(name, "stopping" | "closed"), "{name}");
            assert_eq!(state.holds.get(&key).map(|hold| hold.phase.clone()), expected, "{name}");
            assert_eq!(state.layer_builds_owed.contains(&key), owed, "{name}");
            if name == "closing" {
                assert_eq!(state.holds[&key].waits_for.as_deref(), Some("the index of /r is being closed"));
                let waiting = crate::LayerState::Waiting { message: "the index of /r is being closed".into() };
                assert_eq!(super::super::status_view::StatusView::new(&state).layer_state(&key), Some(waiting));
            }
            let jobs = state.queue.state().waiting;
            assert_eq!(jobs.len(), count, "{name}");
            assert!(jobs.iter().all(|job| job.kind == JobKind::Open && job.root == "/r"), "{name}");
        }
    }
}
