// codechi:test zut
use std::fs;

use crate::discover::read_gitignore_patterns;

#[test]
fn treats_a_missing_file_as_absent() {
    assert!(read_gitignore_patterns(&crate::DiskFileSource, std::path::Path::new("/nonexistent/tessera/.gitignore")).is_empty());
}

#[cfg(test)]
mod integration {
    use super::*;

    fn temp_file(name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("tessera-gi-{}-{name}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(".gitignore"), bytes).unwrap();
        dir.join(".gitignore")
    }

    #[test]
    fn reads_the_lines_of_crlf_or_lf_text() {
        let path = temp_file("text", b"node_modules/\r\n*.log\n");
        assert_eq!(read_gitignore_patterns(&crate::DiskFileSource, &path), ["node_modules/", "*.log"]);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn skips_a_file_that_is_not_text() {
        let mut dlp = vec![0x00, 0x00];
        dlp.extend("[notice][user]".encode_utf16().flat_map(u16::to_le_bytes));
        dlp.extend([0x5b, 0x99, 0xc3, 0x28, 0x5c, 0x5b, 0xff, 0xfd]);
        let path = temp_file("dlp", &dlp);
        assert!(read_gitignore_patterns(&crate::DiskFileSource, &path).is_empty());
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
