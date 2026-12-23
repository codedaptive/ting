// codechi:test zit
#![cfg(unix)]

use std::ffi::CString;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use shared::test_repo::TempDir;
use shared::FileSource;
use source_files::{
    load_scan_config, scan_directory_with_options, DiskFileSource, ScanConfig,
    MAX_SOURCE_FILE_SIZE_BYTES,
};

fn make_fifo(path: &Path) {
    let c_path = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: c_path is a valid NUL-terminated string that outlives the call.
    assert_eq!(unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) }, 0, "mkfifo {}", path.display());
}

#[test]
fn disk_read_file_reads_regular_files_and_refuses_other_paths() {
    for name in ["regular", "oversize", "symlink to file", "fifo", "symlink to fifo", "directory", "missing"] {
        let tree = TempDir::new("scope-file-read");
        let path = tree.path.join("scope");
        let expected = match name {
            "regular" => {
                fs::write(&path, b"scope\nbytes\0").unwrap();
                Some(b"scope\nbytes\0".to_vec())
            }
            "oversize" => {
                let bytes = vec![b'x'; usize::try_from(MAX_SOURCE_FILE_SIZE_BYTES + 1).unwrap()];
                fs::write(&path, &bytes).unwrap();
                Some(bytes)
            }
            "symlink to file" => {
                let target = tree.path.join("target");
                fs::write(&target, b"linked scope\n").unwrap();
                symlink(target, &path).unwrap();
                Some(b"linked scope\n".to_vec())
            }
            "fifo" => {
                make_fifo(&path);
                None
            }
            "symlink to fifo" => {
                let target = tree.path.join("target");
                make_fifo(&target);
                symlink(target, &path).unwrap();
                None
            }
            "directory" => {
                fs::create_dir(&path).unwrap();
                None
            }
            "missing" => None,
            _ => unreachable!(),
        };
        let actual = DiskFileSource.read_file(&path, u64::MAX).ok().and_then(|read| read.bytes);
        if name == "oversize" {
            assert_eq!(actual.as_ref().map(Vec::len), Some(1_048_577), "{name}");
        }
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn scan_directory_with_options_handles_fifo_and_symlinked_gitignore() {
    for name in ["fifo", "symlink to regular file"] {
        let tree = TempDir::new("scope-file-walk");
        let target = TempDir::new("scope-file-ignore-target");
        fs::write(tree.path.join("keep.rs"), "fn keep() {}\n").unwrap();
        fs::write(tree.path.join("drop.log.rs"), "fn drop_file() {}\n").unwrap();
        match name {
            "fifo" => make_fifo(&tree.path.join(".gitignore")),
            "symlink to regular file" => {
                fs::write(target.path.join("ignore"), "*.log.rs\n").unwrap();
                symlink(target.path.join("ignore"), tree.path.join(".gitignore")).unwrap();
            }
            _ => unreachable!(),
        }
        let files = scan_directory_with_options(&tree.path, &ScanConfig::default(), None, None);
        assert!(files.iter().any(|path| path == "keep.rs"), "{name}: keep.rs missing");
        assert_eq!(
            files.iter().any(|path| path == "drop.log.rs"),
            name == "fifo",
            "{name}: drop.log.rs visibility"
        );
    }
}

#[test]
fn load_scan_config_with_fifo_returns_defaults_and_walks() {
    let tree = TempDir::new("scope-file-config");
    make_fifo(&tree.path.join("ccting.json"));
    fs::write(tree.path.join("keep.rs"), "fn keep() {}\n").unwrap();
    let config = load_scan_config(&tree.path);
    assert_eq!(config, ScanConfig::default(), "fifo config defaults");
    let files = scan_directory_with_options(&tree.path, &config, None, None);
    assert!(files.iter().any(|path| path == "keep.rs"), "fifo config walk: keep.rs missing");
}
