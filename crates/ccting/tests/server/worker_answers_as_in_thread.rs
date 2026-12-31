// codechi:test rit
use crate::fixture::{git, init_repo, TempDir};
use ::builder::{BuilderRequest, BuilderService, WorkerCommand};
use ::builder_process::BuilderProcessOptions;
use serde_json::{json, Value};
#[cfg(unix)]
use std::io::{BufRead, BufReader, Write};
#[cfg(unix)]
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

const PROGRAM: &str = env!("CARGO_BIN_EXE_ccting");
const GUARD: Duration = Duration::from_secs(600);

fn fixture(tmp: &TempDir) -> String {
    let root = init_repo(&tmp.path.join("repo"));
    std::fs::write(
        root.join("src/app/call.ts"),
        "function answer() { return 42; }\nexport function call() { return answer(); }\n",
    )
    .unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "call"]);
    root.to_str().unwrap().into()
}

fn receive(lines: &mpsc::Receiver<String>, key: &str, expected: Value) -> Value {
    let deadline = Instant::now() + GUARD;
    loop {
        let line = lines.recv_timeout(deadline.saturating_duration_since(Instant::now())).unwrap();
        let message: Value = serde_json::from_str(&line).unwrap();
        if message[key] == expected {
            return message;
        }
    }
}

fn build(lines: &mpsc::Receiver<String>) -> Value {
    let mut reply = receive(lines, "id", json!(1));
    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(reply["result"]["build"]["success"], true, "{reply}");
    let mut answer = reply["result"]["build"].take();
    answer.as_object_mut().unwrap().remove("totalMs");
    answer
}

fn service_build(worker: Option<WorkerCommand>) -> Value {
    let tmp = TempDir::new("service-build");
    let root = fixture(&tmp);
    let (tx, lines) = mpsc::channel();
    let mut options = BuilderProcessOptions::new(tmp.path.join("state")).service;
    options.home = Some(tmp.path.clone());
    options.send = Arc::new(move |message| {
        let _ = tx.send(message.to_line());
    });
    options.worker = worker;
    let service = BuilderService::start(options).unwrap();
    service.handle(BuilderRequest::Init { id: 1, root, folder: None });
    let answer = build(&lines);
    service.stop(GUARD);
    answer
}

#[test]
fn cold_build_in_worker_matches_in_thread() {
    let expected = service_build(None);
    let actual = service_build(Some(WorkerCommand {
        program: PROGRAM.into(),
        args: vec!["worker".into()],
        envs: vec![],
    }));
    assert_eq!(actual, expected);
}

#[cfg(unix)]
struct Builder(Child);

#[cfg(unix)]
impl Drop for Builder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(unix)]
#[test]
fn builder_command_matches_in_thread() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let expected = service_build(None);
    let tmp = TempDir::new("builder-build");
    let root = fixture(&tmp);
    let bin = tmp.path.join("bin");
    fs::create_dir(&bin).unwrap();
    let exe = bin.join("ccting");
    if fs::hard_link(PROGRAM, &exe).is_err() {
        fs::copy(PROGRAM, &exe).unwrap();
        fs::set_permissions(&exe, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let mut builder = Builder(
        Command::new(&exe)
            .arg("builder")
            .env("HOME", &tmp.path)
            .env("CCTING_STATE_DIR", tmp.path.join("state"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let stdout = builder.0.stdout.take().unwrap();
    let (tx, lines) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    receive(&lines, "op", json!("ready"));
    let spawned = tmp.path.join("spawned");
    let next = bin.join("ccting.next");
    let quote = |path: &str| format!("'{}'", path.replace('\'', "'\\''"));
    let script = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> {}\nexec {} \"$@\"\n",
        quote(spawned.to_str().unwrap()),
        quote(PROGRAM),
    );
    fs::write(&next, script).unwrap();
    fs::set_permissions(&next, fs::Permissions::from_mode(0o755)).unwrap();
    fs::rename(next, exe).unwrap();
    let request = json!({"id": 1, "op": "init", "root": root});
    writeln!(builder.0.stdin.as_mut().unwrap(), "{request}").unwrap();
    assert_eq!(build(&lines), expected);
    drop(builder.0.stdin.take());
    builder.0.wait().unwrap();
    assert_eq!(fs::read_to_string(spawned).unwrap(), "worker\n");
}
