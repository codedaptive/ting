use host_lock_writer::writer_lock_held_message;
use shared::PROGRAM_NAME;
use std::path::Path;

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
