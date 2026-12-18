// codechi:test rit
use std::fs;
use std::path::PathBuf;

use super::{read_bounded_source, MAX_SOURCE_FILE_SIZE_BYTES};

fn source_file(name: &str, bytes: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tessera-bounded-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("source.ts");
    fs::write(&file, bytes).unwrap();
    file
}

#[test]
#[ignore = "real temp dir"]
fn returns_the_bytes_up_to_the_limit_and_none_past_it() {
    let limit = MAX_SOURCE_FILE_SIZE_BYTES as usize;
    for size in [0, 100, limit, limit + 1] {
        let file = source_file(&format!("size{size}"), &vec![b'a'; size]);
        let read = read_bounded_source(&file).unwrap();
        assert_eq!(read.stat.size, size as u64);
        if size > limit {
            assert!(read.bytes.is_none(), "{size}");
        } else {
            assert_eq!(read.bytes.as_ref().map(Vec::len), Some(size));
        }
        fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }
}

#[test]
#[ignore = "real temp dir"]
fn returns_multibyte_source_byte_for_byte() {
    let text = "export const greeting = \"こんにちは 🌿\";";
    let file = source_file("multibyte", text.as_bytes());
    assert_eq!(read_bounded_source(&file).unwrap().bytes.unwrap(), text.as_bytes());
    fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
#[ignore = "real temp dir"]
fn records_the_modified_time_in_whole_milliseconds() {
    let file = source_file("mtime", b"x");
    let read = read_bounded_source(&file).unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    assert!(read.stat.modified_at > 0 && read.stat.modified_at <= now);
    fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
#[ignore = "real temp dir"]
fn refuses_a_directory() {
    let file = source_file("dir", b"x");
    let err = read_bounded_source(file.parent().unwrap()).unwrap_err();
    assert_eq!(err.to_string(), "Source path is not a regular file");
    fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn a_missing_path_is_not_found() {
    let err = read_bounded_source(std::path::Path::new("/nonexistent/tessera/x.ts")).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
}

#[cfg(unix)]
mod fifo {
    use std::fs;
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};
    use std::sync::mpsc;
    use std::thread::{self, JoinHandle};

    use super::read_bounded_source;

    const NOT_REGULAR: &str = "Source path is not a regular file";

    type Outcome = Result<Option<Vec<u8>>, String>;

    fn fresh_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tessera-bounded-fifo-{}-{name}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        dir
    }

    fn make_fifo(path: &Path) {
        let c_path = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
        // SAFETY: c_path is a valid NUL-terminated string that outlives the call.
        assert_eq!(unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) }, 0, "mkfifo {}", path.display());
    }

    fn read_outcome(path: &Path) -> Outcome {
        read_bounded_source(path).map(|read| read.bytes).map_err(|err| err.to_string())
    }

    // A reader waiting in FIFO open lets the non-blocking writer open succeed. Otherwise this depends on the
    // worker's stat/open/fstat progressing, like any test calling them; there is no clock in the verdict.
    fn release_and_join<T>(reader: JoinHandle<T>, fifo: &Path) {
        while !reader.is_finished() {
            match fs::OpenOptions::new().write(true).custom_flags(libc::O_NONBLOCK).open(fifo) {
                Ok(_) => break,
                Err(err) if err.raw_os_error() == Some(libc::ENXIO) => thread::yield_now(),
                Err(err) => panic!("FIFO writer open failed: {err}"),
            }
        }
        reader.join().unwrap();
    }

    #[test]
    #[ignore = "real temp dir and threads"]
    fn fifo_refuses_a_writerless_fifo_at_the_path() {
        let dir = fresh_dir("at-path");
        let path = dir.join("source.ts");
        make_fifo(&path);
        let (tx, rx) = mpsc::channel();
        let reader_path = path.clone();
        let reader = thread::spawn(move || tx.send(read_outcome(&reader_path)).unwrap());
        release_and_join(reader, &path);
        let outcome = rx.recv().unwrap();
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(outcome, Err(NOT_REGULAR.to_string()));
    }

}
