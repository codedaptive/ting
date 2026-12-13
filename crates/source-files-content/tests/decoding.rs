use source_data::BoundedSource;
use source_data::SourceStat;
use source_model::hash_content;
use source_model::indexed_text;
use source_model::utf16_prefix_lossy;
use source_model::MPEG_TS_SNIFF_BYTES;

fn source(bytes: Option<Vec<u8>>, size: u64) -> BoundedSource {
    BoundedSource {
        stat: SourceStat { size, modified_at: 0 },
        bytes,
    }
}

fn mpeg_ts(packets: usize) -> Vec<u8> {
    let mut x: u32 = 1;
    (0..packets * 188)
        .map(|i| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            if i % 188 == 0 {
                0x47
            } else {
                (x >> 24) as u8
            }
        })
        .collect()
}

#[test]
fn indexed_text_distinguishes_oversize_lossy_text_and_transport_streams() {
    let bytes = mpeg_ts(40);
    let size = bytes.len() as u64;
    assert!(bytes.len() > MPEG_TS_SNIFF_BYTES);
    let video = source(Some(bytes), size);
    for (path, data, expected) in [
        ("big.ts", &source(None, 2_000_000), Some("ccting:oversize:2000000")),
        ("a.py", &source(Some(vec![b'a', 0xff, b'b']), 3), Some("a\u{fffd}b")),
        ("testdata/clip.ts", &video, None),
        ("testdata/CLIP.TS", &video, None),
    ] {
        assert_eq!(indexed_text(path, data).as_deref(), expected, "{path}");
    }
    assert!(indexed_text("testdata/clip.bin", &video).is_some());
}

#[test]
fn a_utf16_prefix_replaces_only_a_split_surrogate_pair() {
    assert_eq!(utf16_prefix_lossy("a\u{1F600}b", 2), "a\u{FFFD}");
    assert_eq!(utf16_prefix_lossy("a\u{1F600}b", 3), "a\u{1F600}");
}

#[test]
fn is_the_sha256_hex_of_the_utf8_text() {
    // Node: crypto.createHash('sha256').update('').digest('hex'), and the same for 'abc'.
    assert_eq!(
        hash_content(""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        hash_content("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
