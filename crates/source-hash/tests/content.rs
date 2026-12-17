use source_data::BoundedSource;
use source_data::{SourceStat, MAX_SOURCE_FILE_SIZE_BYTES};
use source_hash::*;

#[test]
fn indexed_bytes() {
    let mut source = BoundedSource {
        stat: SourceStat {
            size: 1_048_577,
            modified_at: 0,
        },
        bytes: None,
    };
    assert_eq!(indexed_text("a.ts", &source).unwrap(), "ccting:oversize:1048577");
    assert_eq!(indexed_hash(&source), hash_content("ccting:oversize:1048577"));
    source.stat.size = 0;
    source.bytes = Some(vec![]);
    assert_eq!(indexed_hash(&source), hash_content(""));
    assert_eq!(indexed_text("a.ts", &source).unwrap(), "");
    source.stat.size = 1;
    source.bytes = Some(vec![0xff]);
    assert_eq!(indexed_hash(&source), hash_content("�"));
    assert_eq!(indexed_text("a.rs", &source).unwrap(), "�");
    let mut bytes = vec![0; MPEG_TS_SNIFF_BYTES];
    for i in (0..bytes.len()).step_by(188) {
        bytes[i] = b'G';
    }
    source.bytes = Some(bytes);
    assert!(indexed_text("a.TS", &source).is_none());
    assert!(indexed_text("a.bin", &source).is_some());
}

#[test]
fn stamps_and_hash_input() {
    let limit = MAX_SOURCE_FILE_SIZE_BYTES;
    assert_eq!(limit, 1_048_576);
    assert_eq!(oversize_stamp(0), "ccting:oversize:0");
    assert_eq!(oversize_stamp(u64::MAX), "ccting:oversize:18446744073709551615");
    for size in [0, limit] {
        assert_eq!(indexed_hash_input(size, || "contents".into()), "contents");
    }
    assert_eq!(indexed_hash_input(limit + 1, || panic!()), "ccting:oversize:1048577");
}

#[test]
fn packets() {
    assert!(has_mpeg_ts_extension("a.TS"));
    assert!(!has_mpeg_ts_extension(".ts") && !has_mpeg_ts_extension("x.tsx"));
    let mut head = vec![b' '; MPEG_TS_SNIFF_BYTES];
    for i in (0..head.len()).step_by(188) {
        head[i] = b'G';
    }
    head[1..47].fill(0);
    assert!(!is_mpeg_transport_stream(&head));
    head[47] = 0;
    assert!(is_mpeg_transport_stream(&head));
    assert!(!is_mpeg_transport_stream(&head[..188 * 15]));
    head[188] = 0;
    assert!(!is_mpeg_transport_stream(&head));
}
