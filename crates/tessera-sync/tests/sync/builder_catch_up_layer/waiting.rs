use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_catch_up_layer_answers_caught_up_on_a_held_layer_and_leaves_it_current", move || {
        let f = Fixture::new("catch-up-layer-client");
        let mut options = client_options(&f.state, Duration::from_secs(20));
        options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
        let guard = TestClient::start(options);
        let client = guard.client.as_ref().unwrap();
        let root = f.layer.to_str().unwrap();
        assert_eq!(client.ensure(root, None), EnsureOutcome::Ready { root: root.into() });
        client.caught_up(root);
        f.mark();
        assert!(matches!(client.catch_up_layer(root, EVENT_HANG_GUARD), Ok(CatchUpOutcome::CaughtUp)));
        assert_eq!(read_layer_currency(&f.state, &f.layer).unwrap(), Some(OverlayCurrency::Current));
    });

    cases.check("zit_catch_up_layer_times_out_behind_a_running_job_and_a_later_call_answers_caught_up", move || {
        let f = Fixture::new("catch-up-layer-wire");
        let cold = f.tree.root.join("cold");
        write(&cold, "b.rs", "pub fn b() {}\n");
        git(&cold, &["init", "-q"]);
        git(&cold, &["add", "."]);
        git(&cold, &["commit", "-q", "-m", "cold"]);
        let root = f.layer.to_str().unwrap();
        let cold_root = cold.to_str().unwrap();
        let (entered_tx, entered_rx) = mpsc::channel();
        let mut release_tx = None;
        let (mut wire, jobs, serving) = in_process_with(&f.state, |options| {
            let (sender, receiver) = mpsc::channel::<()>();
            release_tx = Some(sender);
            let release_rx = Mutex::new(receiver);
            let watch_options = options.watch_options.clone();
            options.watch_options = Arc::new(move || {
                let mut options = watch_options();
                options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
                options
            });
            options.env = Arc::new(move |name| {
                if name == "CCTING_BUILDER_COLD_BUILD_DELAY_MS" {
                    let _ = entered_tx.send(());
                    let _ = release_rx.lock().unwrap().recv();
                    None
                } else {
                    std::env::var(name).ok()
                }
            });
        });
        // The sender drops before the serving guard, including on unwind.
        let release_tx = release_tx.unwrap();
        let not_held = wire.request("catchUpLayer", json!({"root": cold_root, "timeoutMs": 50}));
        assert_eq!(not_held["ok"], false, "{not_held}");
        assert_eq!(not_held["errorName"], "NotHeldError", "{not_held}");
        let ensured = wire.request("ensure", json!({"projectPath": root}));
        assert_eq!(ensured["result"]["kind"], "ready", "{ensured}");
        assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
        f.mark();
        let end = format!(" job end catch-up {root} ok");
        let previous_ends = jobs.all().iter().filter(|line| line.ends_with(&end)).count();
        let building = wire.request("ensure", json!({"projectPath": cold_root}));
        assert_eq!(building["result"]["kind"], "building", "{building}");
        entered_rx.recv_timeout(EVENT_HANG_GUARD).expect("cold build entered the gate");
        let timed_out = wire.request("catchUpLayer", json!({"root": root, "timeoutMs": 50}));
        assert_eq!(timed_out["ok"], true, "{timed_out}");
        assert_eq!(timed_out["result"], json!({"kind": "timedOut"}), "{timed_out}");
        drop(release_tx);
        assert!(jobs.wait_for(|lines| lines.iter().filter(|line| line.ends_with(&end)).count() > previous_ends), "{:?}", jobs.all());
        let caught_up = wire.request("catchUpLayer", json!({"root": root, "timeoutMs": 600_000}));
        assert_eq!(caught_up["ok"], true, "{caught_up}");
        assert_eq!(caught_up["result"], json!({"kind": "caughtUp"}), "{caught_up}");
        assert_eq!(read_layer_currency(&f.state, &f.layer).unwrap(), Some(OverlayCurrency::Current));
        wire.close();
        serving.join().unwrap();
    });
}
