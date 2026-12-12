use crate::cli_server::Server;
use crate::fixture::{init_repo, TempDir};
use crate::process_slot::process_slot;
use std::io::Read;
use std::process::Stdio;
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn zit_init_with_piped_stdout_reaches_eof_while_server_runs() {
    let _slot = process_slot(false);
    let tmp = TempDir::new("init-pipe-eof");
    let root = init_repo(&tmp.path.join("repo"));
    let server = Server::outside_root();
    let mut child = server
        .command(&root)
        .env_remove("CCTING_DIR")
        .args(["init", "-y"])
        .arg(&root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn init");

    let mut stdout = child.stdout.take().unwrap();
    let mut stderr = child.stderr.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut output = String::new();
        let result = stdout.read_to_string(&mut output).map(|_| output);
        let _ = tx.send(result);
    });
    std::thread::spawn(move || {
        let mut output = Vec::new();
        let _ = stderr.read_to_end(&mut output);
    });

    let stdout = match rx.recv_timeout(Duration::from_secs(120)) {
        Ok(result) => result.expect("read stdout"),
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            panic!("stdout never reached EOF: {error}");
        }
    };
    assert_eq!(child.wait().expect("wait for init").code(), Some(0));
    assert!(stdout.contains("Initialized in"), "init: {stdout}");
    assert!(server.state.join("server.pid").exists());
}
