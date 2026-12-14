use super::*;

#[test]
fn index_fixture_stops_server_and_builder_on_unwind() {
    let _slot = process_slot(true);
    let mut children = Vec::new();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let project = Project::new();
        project.init_env(&[("CCTING_NO_WATCH", "1")]);
        let state = project.0.join("state");
        let sync = run_output(&project.0, &state, &[("CCTING_NO_WATCH", "1")], &["sync"]);
        assert!(sync.status.success(), "{sync:?}");
        for file in ["server.pid", "builder.pid"] {
            let lock: serde_json::Value = serde_json::from_slice(&std::fs::read(state.join(file)).unwrap()).unwrap();
            let pid = i32::try_from(lock["pid"].as_i64().unwrap()).unwrap();
            assert!(pid > 1);
            // SAFETY: signal zero only checks that the fixture's process exists.
            assert_eq!(unsafe { libc::kill(pid, 0) }, 0);
            children.push(pid);
        }
        panic!("simulate failure after indexing");
    }));
    assert!(result.is_err());
    assert_eq!(children.len(), 2, "both processes must have started");
    for pid in children {
        // SAFETY: signal zero does not alter the process.
        assert_eq!(unsafe { libc::kill(pid, 0) }, -1, "process {pid} outlived its fixture");
        assert_eq!(std::io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
    }
}
