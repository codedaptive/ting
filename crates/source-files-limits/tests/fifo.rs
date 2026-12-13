#![cfg(unix)]

use std::fs;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};

use shared::test_support::TempDir;
use source_files_limits::{open_source, read_bounded_source, read_bounded_with};

const NOT_REGULAR: &str = "Source path is not a regular file";

fn make_fifo(path: &Path) {
    let c_path = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: c_path is a valid NUL-terminated string that outlives the call.
    assert_eq!(
        unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) },
        0,
        "mkfifo {}",
        path.display()
    );
}

fn read_outcome(path: &Path) -> Result<Option<Vec<u8>>, String> {
    read_bounded_source(path)
        .map(|read| read.bytes)
        .map_err(|err| err.to_string())
}

// A reader waiting in FIFO open lets the non-blocking writer open succeed. Otherwise this depends on the
// worker's stat/open/fstat progressing, like any test calling them; there is no clock in the verdict.
fn release_and_join<T>(reader: JoinHandle<T>, fifo: &Path) {
    while !reader.is_finished() {
        match fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(fifo)
        {
            Ok(_) => break,
            Err(err) if err.raw_os_error() == Some(libc::ENXIO) => thread::yield_now(),
            Err(err) => panic!("FIFO writer open failed: {err}"),
        }
    }
    reader.join().unwrap();
}

#[test]
fn fifo_refuses_a_writerless_fifo_at_the_path() {
    let dir = TempDir::new("at-path");
    let path = dir.join("source.ts");
    make_fifo(&path);
    let (tx, rx) = mpsc::channel();
    let reader_path = path.clone();
    let reader = thread::spawn(move || tx.send(read_outcome(&reader_path)).unwrap());
    release_and_join(reader, &path);
    let outcome = rx.recv().unwrap();
    assert_eq!(outcome, Err(NOT_REGULAR.to_string()));
}

#[test]
fn a_fifo_swapped_in_after_the_pre_stat_is_refused_by_the_non_blocking_open() {
    let dir = TempDir::new("swap");
    let path = dir.join("source.ts");
    let fifo = dir.join("fifo");
    let stage = dir.join("stage");
    fs::write(&path, b"source").unwrap();
    make_fifo(&fifo);
    let opening = Arc::new(AtomicBool::new(false));
    let opened = Arc::new(AtomicBool::new(false));
    let non_blocking = Arc::new(Mutex::new(None));
    let (tx, rx) = mpsc::channel();
    let reader = {
        let (path, fifo) = (path.clone(), fifo.clone());
        let (opening, opened, non_blocking) = (opening.clone(), opened.clone(), non_blocking.clone());
        thread::spawn(move || {
            let outcome = read_bounded_with(&path, |path| {
                fs::hard_link(&fifo, &stage).unwrap();
                fs::rename(&stage, path).unwrap();
                opening.store(true, Ordering::SeqCst);
                let result = open_source(path);
                if let Ok(file) = &result {
                    // SAFETY: file owns a live descriptor and F_GETFL takes no additional argument.
                    let flags = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GETFL) };
                    assert_ne!(flags, -1, "F_GETFL failed: {}", io::Error::last_os_error());
                    *non_blocking.lock().unwrap() = Some(flags & libc::O_NONBLOCK != 0);
                }
                opened.store(true, Ordering::SeqCst);
                result
            });
            tx.send(outcome.map(|read| read.bytes).map_err(|err| err.to_string()))
                .unwrap();
        })
    };
    while !opening.load(Ordering::SeqCst) && !reader.is_finished() {
        thread::yield_now();
    }
    // A reader waiting in FIFO open lets the non-blocking writer open succeed. Otherwise this depends on the
    // worker's stat/open/fstat progressing, like any test calling them; there is no clock in the verdict.
    while !reader.is_finished() && !opened.load(Ordering::SeqCst) {
        match fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&fifo)
        {
            Ok(_) => break,
            Err(err) if err.raw_os_error() == Some(libc::ENXIO) => thread::yield_now(),
            Err(err) => panic!("FIFO writer open failed: {err}"),
        }
    }
    reader.join().unwrap();
    let outcome = rx.recv().unwrap();
    let flag = *non_blocking.lock().unwrap();
    assert_eq!(outcome, Err(NOT_REGULAR.to_string()));
    assert_eq!(flag, Some(true));
}
