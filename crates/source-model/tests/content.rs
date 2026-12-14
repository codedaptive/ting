use source_data::BoundedSource;
use source_data::SourceStat;
use source_model::*;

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
    assert_eq!(
        hash_content(""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}
