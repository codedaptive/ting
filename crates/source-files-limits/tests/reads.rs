use shared::test_support::TempDir;
use std::fs;

use source_data::MAX_SOURCE_FILE_SIZE_BYTES;
use source_files_limits::read_bounded_source;

#[test]
fn returns_the_bytes_up_to_the_limit_and_none_past_it() {
    let limit = MAX_SOURCE_FILE_SIZE_BYTES as usize;
    for size in [0, 100, limit, limit + 1] {
        let temp = TempDir::new("size");
        let file = temp.join("source.ts");
        fs::write(&file, vec![b'a'; size]).unwrap();
        let read = read_bounded_source(&file).unwrap();
        assert_eq!(read.stat.size, size as u64);
        let modified = fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(
            read.stat.modified_at,
            modified.duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64
        );
        if size > limit {
            assert!(read.bytes.is_none(), "{size}");
        } else {
            assert_eq!(read.bytes.as_ref().map(Vec::len), Some(size));
        }
    }
}

#[test]
fn a_nonregular_path_and_an_absent_path_have_distinct_io_errors() {
    let dir = TempDir::new("not-a-file");
    assert_eq!(
        read_bounded_source(&dir.path).unwrap_err().kind(),
        std::io::ErrorKind::InvalidInput
    );
    assert_eq!(
        read_bounded_source(&dir.join("missing.ts")).unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
}

#[test]
fn metadata_and_timeout() {
    use source_files_limits::{parse_timeout_ms, stat, stat_of};
    let temp = TempDir::new("stat");
    let path = temp.join("file");
    assert_eq!(stat(&path).unwrap_err().kind(), std::io::ErrorKind::NotFound);
    assert_eq!(stat(&temp.path).unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
    fs::write(&path, "hello").unwrap();
    let meta = fs::metadata(&path).unwrap();
    let current = stat(&path).unwrap();
    assert_eq!(current.size, 5);
    assert_eq!(current.modified_at, stat_of(&meta, 1).modified_at);
    assert_eq!(stat_of(&meta, 1).size, 1);
    let raw = std::env::var("CCTING_PARSE_TIMEOUT_MS").ok();
    assert_eq!(
        parse_timeout_ms(),
        source_model::resolve_parse_timeout_ms(raw.as_deref())
    );
}
