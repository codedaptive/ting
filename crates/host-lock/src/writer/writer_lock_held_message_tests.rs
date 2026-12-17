// codechi:test zit
use super::{writer_lock_held_message, WriterLockInfo};
use std::path::Path;
use ::shared::PROGRAM_NAME;

#[test]
fn executable_hints_use_program_name_in_the_writer_stop_guidance() {
    let text = writer_lock_held_message(None, Path::new("/p/.ccting/writer.pid"));
    assert_eq!(
        text,
        format!(
            "Ting writer lock held by another process. Only one live MCP writer may serve a project (auto-sync / index). \
             Stop the other server (if it is the shared daemon, stop it with `{PROGRAM_NAME} daemon --stop`; otherwise end \
             the other MCP session). \
             If that process is not a Ting server, delete /p/.ccting/writer.pid"
        )
    );
}

#[test]
fn names_the_holder_and_what_to_do() {
    let holder = WriterLockInfo {
        pid: 42,
        mode: "builder".into(),
        started_at: 1,
        ready: None,
        root: None,
        dir_id: None,
        db_id: None,
        pid_start: None,
    };
    let path = Path::new("/p/.ccting/writer.pid");
    let text = writer_lock_held_message(Some(&holder), path);
    assert!(
        text.starts_with("Ting writer lock held by PID 42 (builder mode). "),
        "{text}"
    );
    assert!(
        text.contains(&format!("`{PROGRAM_NAME} daemon --stop`")),
        "{text}"
    );
    assert!(text.ends_with("delete /p/.ccting/writer.pid"), "{text}");
    let unknown = writer_lock_held_message(None, path);
    assert!(
        unknown.starts_with("Ting writer lock held by another process. "),
        "{unknown}"
    );
}
