// codechi:test rit
//! Tests of `own_file_read`: real temp files, so all in the integration group.

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use repo_state::git::temp_dir;
use super::OwnFile;

mod integration {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn s124_own_file_reads_identity_and_bytes() {
        let root = temp_dir("own-file-read");
        let path = root.join("file");
        std::fs::write(&path, b"owned\0bytes").unwrap();
        let metadata = std::fs::metadata(&path).unwrap();
        let found = OwnFile::read(&path).unwrap();
        assert_eq!(found.dev, metadata.dev());
        assert_eq!(found.ino, metadata.ino());
        assert_eq!(found.content, b"owned\0bytes");
    }

    #[test]
    fn s124_own_file_missing_is_none() {
        let root = temp_dir("own-file-missing");
        assert_eq!(OwnFile::read(&root.join("missing")), None);
    }

    /// Off unix a file that exists still gives no identity, so a failed seed's cleanup takes nothing.
    #[cfg(not(unix))]
    #[test]
    fn own_file_off_unix_has_no_identity() {
        let root = temp_dir("own-file-off-unix");
        let path = root.join("file");
        std::fs::write(&path, b"owned").unwrap();
        assert_eq!(OwnFile::read(&path), None);
    }
}
