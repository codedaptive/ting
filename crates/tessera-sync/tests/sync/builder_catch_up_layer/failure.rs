use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_catch_up_layer_fails_with_the_jobs_own_failure", move || {
        let f = Fixture::new("catch-up-layer-job-failure");
        let root = f.layer.to_str().unwrap();
        let (mut wire, jobs, serving) = in_process_with(&f.state, |options| {
            let watch_options = options.watch_options.clone();
            options.watch_options = Arc::new(move || {
                let mut options = watch_options();
                options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
                options
            });
        });
        let ensured = wire.request("ensure", json!({"projectPath": root}));
        assert_eq!(ensured["result"]["kind"], "ready", "{ensured}");
        assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
        assert!(::builder_registry::unregister_project(&f.state, &f.layer).unwrap());
        let reply = wire.request("catchUpLayer", json!({"root": root, "timeoutMs": 600_000}));
        assert_eq!(reply["ok"], false, "{reply}");
        assert_eq!(reply["errorName"], "Error", "{reply}");
        assert_eq!(reply["error"], format!("{root} is no longer registered over a base"), "{reply}");
        wire.close();
        serving.join().unwrap();
    });
}
