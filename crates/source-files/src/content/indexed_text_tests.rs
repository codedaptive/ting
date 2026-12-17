// codechi:test zit
use super::indexed_text;
use crate::BoundedSource;
use crate::SourceStat;
use crate::MPEG_TS_SNIFF_BYTES;

fn source(bytes: Option<Vec<u8>>, size: u64) -> BoundedSource {
    BoundedSource { stat: SourceStat { size, modified_at: 0 }, bytes }
}

fn mpeg_ts(packets: usize) -> Vec<u8> {
    let mut x: u32 = 1;
    (0..packets * 188)
        .map(|i| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            if i % 188 == 0 { 0x47 } else { (x >> 24) as u8 }
        })
        .collect()
}

#[test]
fn is_the_text_of_a_file_within_the_limit() {
    let text = indexed_text("src/a.ts", &source(Some(b"export const a = 1;".to_vec()), 19));
    assert_eq!(text.as_deref(), Some("export const a = 1;"));
}

#[test]
fn is_the_stamp_for_an_oversize_file() {
    assert_eq!(indexed_text("big.ts", &source(None, 2_000_000)).as_deref(), Some("ccting:oversize:2000000"));
}

#[test]
fn decodes_invalid_utf8_lossily_as_node_does() {
    let text = indexed_text("a.py", &source(Some(vec![b'a', 0xff, b'b']), 3)).unwrap();
    assert_eq!(text, "a\u{fffd}b");
}

#[test]
fn is_none_for_a_ts_named_transport_stream() {
    let bytes = mpeg_ts(40);
    assert!(bytes.len() > MPEG_TS_SNIFF_BYTES);
    assert!(indexed_text("testdata/clip.ts", &source(Some(bytes.clone()), bytes.len() as u64)).is_none());
    assert!(indexed_text("testdata/CLIP.TS", &source(Some(bytes.clone()), bytes.len() as u64)).is_none());
    // The same bytes under another name are not checked: only `.ts` is shared with video.
    assert!(indexed_text("testdata/clip.bin", &source(Some(bytes.clone()), bytes.len() as u64)).is_some());
}
