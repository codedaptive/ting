// codechi:test zut
use super::index_write_reply::index_write_reply;
use serde_json::{json, Value};
use std::io::{self, Cursor, Write};
use std::path::Path;

struct FailingWriter;
impl Write for FailingWriter {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> { Err(io::Error::other("write failed")) }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

#[test]
fn zut_index_write_reply_sends_the_request_and_returns_the_reply_with_its_id() {
    let seeded = json!({"id":"seed","result":{"routed":true,"result":{"kind":"noSibling"}}});
    let plain = json!({"op":"seed","root":"/r"});
    let in_folder = json!({"op":"seed","root":"/r","folder":".custom"});
    let rows: [(&str, &str, Option<&str>, Option<Value>, &Value); 7] = [
        ("reply", "{\"id\":\"seed\",\"result\":{\"routed\":true,\"result\":{\"kind\":\"noSibling\"}}}\n", None, Some(seeded.clone()), &plain),
        ("reply in a folder", "{\"id\":\"seed\",\"result\":{\"routed\":true,\"result\":{\"kind\":\"noSibling\"}}}\n", Some(".custom"), Some(seeded.clone()), &in_folder),
        ("skips notifications and other ids", "{\"method\":\"ccting/indexWriteEvent\"}\n{\"id\":\"sync\",\"result\":{}}\n{\"id\":\"seed\",\"result\":{\"routed\":true,\"result\":{\"kind\":\"noSibling\"}}}\n", None, Some(seeded), &plain),
        ("error reply", "{\"id\":\"seed\",\"error\":{\"message\":\"boom\"}}\n", None, Some(json!({"id":"seed","error":{"message":"boom"}})), &plain),
        ("end before the reply", "{\"id\":\"other\"}\n", None, None, &plain),
        ("nothing", "", None, None, &plain),
        ("not JSON", "not json\n{\"id\":\"seed\",\"result\":{}}\n", None, None, &plain),
    ];
    for (name, input, folder, expected, params) in rows {
        let mut output = Vec::new();
        assert_eq!(index_write_reply(Cursor::new(input.as_bytes()), &mut output, "seed", Path::new("/r"), folder), expected, "{name}");
        let lines: Vec<Value> = std::str::from_utf8(&output).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
        assert_eq!(lines, vec![json!({"ccting_client":1,"control":1,"pid":std::process::id(),"hostPid":null}), json!({"jsonrpc":"2.0","id":"seed","method":"ccting/indexWrite","params":params})], "{name}");
    }
    assert_eq!(index_write_reply(Cursor::new(b"{\"id\":\"seed\"}\n"), FailingWriter, "seed", Path::new("/r"), None), None, "write failure");
}
