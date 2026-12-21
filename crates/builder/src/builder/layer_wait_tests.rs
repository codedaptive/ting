// codechi:test zut
use std::path::Path;

use super::layer_wait::LayerWait;
use ::host_lock::writer::WriterLockInfo;

#[test]
fn layer_wait_message_names_the_blocker() {
    let holder = WriterLockInfo {
        pid: 42,
        mode: "builder".into(),
        started_at: 0,
        ready: None,
        root: None,
        dir_id: None,
        db_id: None,
        pid_start: None,
        state_dir: None,
    };
    for (wait, expected) in [
        (
            LayerWait::WriterLock(Some(&holder), Path::new("/r/.ccting/writer.pid")),
            "Ting writer lock held by PID 42 (builder mode). Only one live MCP writer may serve a project (auto-sync / index). \
             Stop the other server (if it is the shared daemon, stop it with `ccting daemon --stop`; otherwise end \
             the other MCP session). If that process is not a Ting server, delete /r/.ccting/writer.pid",
        ),
        (LayerWait::Rebuild, "a rebuild of /r is under way"),
        (LayerWait::PriorBuild, "an earlier build of /r is under way"),
        (LayerWait::Closing, "the index of /r is being closed"),
        (LayerWait::NextOpen, "the next open of /r, which queues its build"),
    ] {
        assert_eq!(wait.message("/r"), expected);
    }
}
