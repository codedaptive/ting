// codechi:test zit
#![cfg(unix)]

use std::fs;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

use super::{open_source, read_bounded_with, MAX_SOURCE_FILE_SIZE_BYTES};
use ::shared::test_support::make_fifo;

const NOT_REGULAR: &str = "Source path is not a regular file";

fn fresh_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tessera-bounded-with-{}-{name}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    dir
}

mod integration {
    use super::*;

    #[test]
    fn the_pre_stat_refuses_before_the_opener_runs() {
        let dir = fresh_dir("pre-stat");
        let fifo = dir.join("fifo");
        make_fifo(&fifo);
        for path in [&dir, &fifo] {
            let called = AtomicBool::new(false);
            let err = read_bounded_with(path, MAX_SOURCE_FILE_SIZE_BYTES, |_| {
                called.store(true, Ordering::SeqCst);
                Err(io::Error::other("opener called"))
            }).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
            assert_eq!(err.to_string(), NOT_REGULAR);
            assert!(!called.load(Ordering::SeqCst));
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_fifo_swapped_in_after_the_pre_stat_is_refused_by_the_non_blocking_open() {
        let dir = fresh_dir("swap");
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
                let outcome = read_bounded_with(&path, MAX_SOURCE_FILE_SIZE_BYTES, |path| {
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
                tx.send(outcome.map(|read| read.bytes).map_err(|err| err.to_string())).unwrap();
            })
        };
        while !opening.load(Ordering::SeqCst) && !reader.is_finished() {
            thread::yield_now();
        }
        while !reader.is_finished() && !opened.load(Ordering::SeqCst) {
            match fs::OpenOptions::new().write(true).custom_flags(libc::O_NONBLOCK).open(&fifo) {
                Ok(_) => break,
                Err(err) if err.raw_os_error() == Some(libc::ENXIO) => thread::yield_now(),
                Err(err) => panic!("FIFO writer open failed: {err}"),
            }
        }
        reader.join().unwrap();
        let outcome = rx.recv().unwrap();
        let flag = *non_blocking.lock().unwrap();
        fs::remove_dir_all(dir).unwrap();
        assert_eq!(outcome, Err(NOT_REGULAR.to_string()));
        assert_eq!(flag, Some(true));
    }

    #[test]
    fn an_oversize_file_is_never_opened() {
        let tmp = ::shared::test_support::TempDir::new("bounded-oversize");
        let path = tmp.join("big.ts");
        fs::write(&path, b"0123456").unwrap();
        let opens = std::sync::atomic::AtomicUsize::new(0);
        let read = read_bounded_with(&path, 6, |path| {
            opens.fetch_add(1, Ordering::SeqCst);
            open_source(path)
        }).unwrap();
        assert_eq!((read.size, read.bytes), (7, None));
        assert_eq!(opens.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn reads_through_the_largest_limit() {
        let tmp = ::shared::test_support::TempDir::new("bounded-limit");
        let path = tmp.join("source.ts");
        fs::write(&path, b"source").unwrap();
        for limit in [6, u64::MAX] {
            let read = read_bounded_with(&path, limit, open_source).unwrap();
            assert_eq!(read.bytes, Some(b"source".to_vec()), "limit {limit}");
        }
    }
}
