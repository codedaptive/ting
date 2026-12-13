use super::*;

/// The same service in a second process: this test binary run again on `builder_service::builder_ownership_handoff`, which
/// serves its stdin and writes its messages to stdout. Killed when dropped.
pub struct OtherBuilder {
    pub wire: Wire,
    _child: TestChild,
}

impl OtherBuilder {
    pub fn start(state_dir: &Path) -> OtherBuilder {
        let mut child = TestChild(Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "builder_service::builder_ownership_handoff", "--nocapture", "--test-threads=1"])
            .env(CHILD_STATE_DIR, state_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap());
        let stdin: ChildStdin = child.0.stdin.take().unwrap();
        let stdout = child.0.stdout.take().unwrap();
        let (requests, outgoing) = mpsc::channel::<String>();
        std::thread::spawn(move || {
            let mut stdin = stdin;
            for line in outgoing {
                if stdin.write_all(line.as_bytes()).and_then(|()| stdin.flush()).is_err() {
                    return;
                }
            }
        });
        let (incoming, messages) = mpsc::channel();
        std::thread::spawn(move || {
            // The test harness writes its own text too (`test ... ` with no newline before the first message), so a
            // message is read from its opening `{"`.
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let Some(at) = line.find("{\"") else { continue };
                if incoming.send(line[at..].to_string()).is_err() {
                    return;
                }
            }
        });
        let requests = Arc::new(Mutex::new(Some(requests)));
        OtherBuilder { wire: Wire { requests, messages, seen: Vec::new(), next_id: 0 }, _child: child }
    }
}
