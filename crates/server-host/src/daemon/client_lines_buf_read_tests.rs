// codechi:test zit
use super::client_lines::ClientLines;
use std::io::BufRead;
use std::sync::mpsc;

#[test]
fn zut_consume_retains_remainder_and_resets_at_chunk_end() {
    let (sender, receiver) = mpsc::channel();
    sender.send(Ok(b"abc\n".to_vec())).unwrap();
    sender.send(Ok(b"next\n".to_vec())).unwrap();
    drop(sender);
    let mut lines = ClientLines { lines: receiver, chunk: Vec::new(), consumed: 0 };

    assert_eq!(lines.fill_buf().unwrap(), b"abc\n");
    lines.consume(2);
    assert_eq!(lines.fill_buf().unwrap(), b"c\n");
    lines.consume(10);
    assert_eq!(lines.fill_buf().unwrap(), b"next\n");
    lines.consume(10);
    assert_eq!(lines.fill_buf().unwrap(), b"");
}
