use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_catch_up_layer_fails_when_the_hold_is_released_while_it_waits", move || {
        let f = Fixture::new("catch-up-layer-release");
        let cold = f.tree.root.join("cold");
        write(&cold, "b.rs", "pub fn b() {}\n");
        git(&cold, &["init", "-q"]);
        git(&cold, &["add", "."]);
        git(&cold, &["commit", "-q", "-m", "cold"]);
        let root = f.layer.to_str().unwrap();
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_sender, release_rx) = mpsc::channel::<()>();
        let release_rx = Mutex::new(release_rx);
        let (enqueued_tx, enqueued_rx) = mpsc::channel();
        let clock = Arc::new(EnqueueClock { armed: AtomicBool::new(false), entered: enqueued_tx });
        let (mut wire, jobs, serving) = in_process_with(&f.state, |options| {
            options.clock = clock.clone();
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
        let release_gate = release_sender;
        let ensured = wire.request("ensure", json!({"projectPath": root}));
        assert_eq!(ensured["result"]["kind"], "ready", "{ensured}");
        assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
        f.mark();
        let building = wire.request("ensure", json!({"projectPath": cold}));
        assert_eq!(building["result"]["kind"], "building", "{building}");
        entered_rx.recv_timeout(EVENT_HANG_GUARD).expect("cold build entered the gate");
        clock.armed.store(true, Ordering::SeqCst);
        let request_root = root.to_string();
        let waiter = std::thread::spawn(move || {
            let reply = wire.request("catchUpLayer", json!({"root": request_root, "timeoutMs": 600_000}));
            (reply, wire)
        });
        enqueued_rx.recv_timeout(EVENT_HANG_GUARD).expect("catch-up entered the queue");
        serving.requests.lock().unwrap().as_ref().unwrap()
            .send(format!("{}\n", json!({"id": 10000, "op": "release", "root": root}))).unwrap();
        let (reply, mut wire) = waiter.join().unwrap();
        drop(release_gate);
        assert_eq!(reply["ok"], false, "{reply}");
        assert_eq!(reply["errorName"], "Error", "{reply}");
        assert_eq!(reply["error"], format!("{root} was released by the index builder"), "{reply}");
        wire.close();
        serving.join().unwrap();
    });

    cases.check("zit_catch_up_layer_fails_when_the_service_stops_while_it_waits", move || {
        let f = Fixture::new("catch-up-layer-stop");
        let cold = f.tree.root.join("cold");
        write(&cold, "b.rs", "pub fn b() {}\n");
        git(&cold, &["init", "-q"]);
        git(&cold, &["add", "."]);
        git(&cold, &["commit", "-q", "-m", "cold"]);
        let root = f.layer.to_str().unwrap();
        let (messages, replies) = mpsc::channel();
        let jobs = Arc::new(crate::builder_service_support::JobLines::default());
        let mut options = crate::builder_service_support::options(&f.state, messages, jobs.clone());
        let watch_options = options.watch_options.clone();
        options.watch_options = Arc::new(move || {
            let mut options = watch_options();
            options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
            options
        });
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_sender, release_rx) = mpsc::channel::<()>();
        let release_rx = Mutex::new(release_rx);
        options.env = Arc::new(move |name| {
            if name == "CCTING_BUILDER_COLD_BUILD_DELAY_MS" {
                let _ = entered_tx.send(());
                let _ = release_rx.lock().unwrap().recv();
                None
            } else {
                std::env::var(name).ok()
            }
        });
        let (enqueued_tx, enqueued_rx) = mpsc::channel();
        let clock = Arc::new(EnqueueClock { armed: AtomicBool::new(false), entered: enqueued_tx });
        options.clock = clock.clone();
        let service = Arc::new(::builder_service::BuilderService::start(options).unwrap());
        let release_gate = release_sender;
        let request = |value: serde_json::Value| ::builder_protocol::BuilderRequest::from_line(&value.to_string()).unwrap();
        service.handle(request(json!({"id": 1, "op": "ensure", "projectPath": root})));
        let ensured = loop {
            let line = replies.recv_timeout(EVENT_HANG_GUARD).unwrap();
            let message: serde_json::Value = serde_json::from_str(&line).unwrap();
            if message["id"] == 1 { break message; }
        };
        assert_eq!(ensured["result"]["kind"], "ready", "{ensured}");
        assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
        f.mark();
        service.handle(request(json!({"id": 2, "op": "ensure", "projectPath": cold})));
        entered_rx.recv_timeout(EVENT_HANG_GUARD).expect("cold build entered the gate");
        clock.armed.store(true, Ordering::SeqCst);
        let waiting_service = service.clone();
        let catch_up = request(json!({"id": 3, "op": "catchUpLayer", "root": root, "timeoutMs": 600_000}));
        let waiter = std::thread::spawn(move || waiting_service.handle(catch_up));
        enqueued_rx.recv_timeout(EVENT_HANG_GUARD).expect("catch-up entered the queue");
        let stopping_service = service.clone();
        let stopping = std::thread::spawn(move || stopping_service.stop(EVENT_HANG_GUARD));
        waiter.join().unwrap();
        drop(release_gate);
        stopping.join().unwrap();
        let reply = loop {
            let line = replies.recv_timeout(EVENT_HANG_GUARD).unwrap();
            let message: serde_json::Value = serde_json::from_str(&line).unwrap();
            if message["id"] == 3 { break message; }
        };
        assert_eq!(reply["ok"], false, "{reply}");
        assert_eq!(reply["errorName"], "Error", "{reply}");
        assert_eq!(reply["error"], "the index builder is stopping", "{reply}");
    });
}
