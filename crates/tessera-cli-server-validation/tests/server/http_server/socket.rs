use super::*;

pub(super) struct Socket {
    writer: UnixStream,
    reader: BufReader<UnixStream>,
}

impl Socket {
    pub(super) fn connect(server: &Server, launch: &Path, focus: &[&str], tools: &str) -> Self {
        let writer = UnixStream::connect(&server.0.socket_path).unwrap();
        writer.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
        let mut reader = BufReader::new(writer.try_clone().unwrap());
        let mut hello = String::new();
        reader.read_line(&mut hello).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&hello).unwrap()["ccting"], "test");
        let mut socket = Self { writer, reader };
        writeln!(socket.writer, "{}", json!({"ccting_client":1, "pid":std::process::id(), "hostPid":null, "launchDir":launch, "focus":focus, "tools":tools})).unwrap();
        socket
    }

    pub(super) fn request(&mut self, body: &Value) -> Value {
        writeln!(self.writer, "{body}").unwrap();
        let mut line = String::new();
        self.reader.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }
}
