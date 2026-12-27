// codechi:test zit
use std::fs;
use std::path::PathBuf;

use super::{read_bounded_source, stat_of};

#[cfg(test)]
mod integration {
    use super::*;

    fn source_file(name: &str, bytes: &[u8]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tessera-stat-of-{}-{name}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("source.ts");
        fs::write(&file, bytes).unwrap();
        file
    }

    #[test]
    fn stat_of_gives_the_size_passed_and_the_whole_ms_mtime_read_bounded_source_records() {
        let file = source_file("stat-of", b"hello");
        let metadata = fs::metadata(&file).unwrap();
        let stat = stat_of(&metadata, 42);
        assert_eq!(stat.size, 42);
        let mtime_ms = metadata.modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
        assert_eq!(stat.modified_at, mtime_ms);
        assert_eq!(stat_of(&metadata, metadata.len()), read_bounded_source(&file).unwrap().stat);
        fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }
}
