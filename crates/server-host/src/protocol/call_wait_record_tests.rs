use super::call_wait_record::call_wait_record;
use serde_json::json;
use std::io::{Result, Write};
use std::path::Path;
use std::time::Duration;

struct Writes(Vec<String>);

impl Write for Writes {
    fn write(&mut self, bytes: &[u8]) -> Result<usize> {
        self.0.push(String::from_utf8(bytes.to_vec()).unwrap());
        Ok(bytes.len())
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

#[test]
fn writes_one_call_wait_line_in_one_write() {
    for (id, root, waited, expected) in [
        (
            json!(7),
            "/work/repo",
            Duration::from_micros(1_500_999),
            "call-wait call=7 folder=/work/repo cause=head-sync job=- waited_ms=1500\n",
        ),
        (
            json!("a \"b\"\n\\c"),
            "/work/my repo",
            Duration::ZERO,
            "call-wait call=\"a \\\"b\\\"\\n\\\\c\" folder=/work/my repo cause=head-sync job=- waited_ms=0\n",
        ),
        (
            json!("cliCommand"),
            "/work/a\nb\rc",
            Duration::from_secs(2),
            "call-wait call=\"cliCommand\" folder=/work/a\\nb\\rc cause=head-sync job=- waited_ms=2000\n",
        ),
    ] {
        let mut out = Writes(Vec::new());
        call_wait_record(&mut out, &id, Path::new(root), waited);
        assert_eq!(out.0, [expected]);
    }
}
