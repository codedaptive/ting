use super::*;

/// One client of a server running on a thread: requests go in through a pipe, answers come back through one.
pub(super) struct Client {
    pub(super) to_server: Option<std::io::PipeWriter>,
    pub(super) from_server: BufReader<std::io::PipeReader>,
    server: Option<std::thread::JoinHandle<std::io::Result<()>>>,
}

impl Client {
    pub(super) fn start(session: Session) -> Client {
        let (server_in, to_server) = std::io::pipe().expect("pipe");
        let (from_server, server_out) = std::io::pipe().expect("pipe");
        let server = std::thread::spawn(move || {
            serve_lines(&session, BufReader::new(server_in), server_out)
        });
        Client {
            to_server: Some(to_server),
            from_server: BufReader::new(from_server),
            server: Some(server),
        }
    }

    pub(super) fn request(&mut self, id: u64, method: &str, params: Value) -> Value {
        let line =
            json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string();
        let writer = self.to_server.as_mut().expect("open");
        writeln!(writer, "{line}").expect("send");
        let mut answer = String::new();
        self.from_server.read_line(&mut answer).expect("answer");
        let reply: Value = serde_json::from_str(&answer).expect("JSON answer");
        assert_eq!(reply["id"], json!(id), "{reply}");
        reply
    }

    pub(super) fn call_text(&mut self, id: u64, arguments: Value) -> String {
        let reply = self.request(
            id,
            "tools/call",
            json!({"name": "explore", "arguments": arguments}),
        );
        assert_eq!(reply["result"]["isError"], Value::Null, "{reply}");
        reply["result"]["content"][0]["text"]
            .as_str()
            .expect("text")
            .to_string()
    }

    /// Closes the server's stdin and waits for it to end, as a client exiting would.
    pub(super) fn close(mut self) {
        drop(self.to_server.take());
        let ended = self
            .server
            .take()
            .expect("running")
            .join()
            .expect("no panic");
        assert!(ended.is_ok(), "{ended:?}");
    }
}

/// The JSON a fake tool answered with. Text that is not JSON is a refusal from the server instead (guidance
/// such as "outside the repository"), so the failure shows it.
pub(super) fn json_text(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("not the tool's JSON ({e}): {text}"))
}
