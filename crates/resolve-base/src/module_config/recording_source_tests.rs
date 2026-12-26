use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::FileSource;

use super::recording_source::RecordingSource;

#[test]
fn zut_recording_source_records_files_read() {
    let memory = MemoryFileSource::from_fixture(
        Path::new("/p/root"),
        &FileSourceFixture::contract(),
        None,
        false,
    );
    for (root, path, bytes, recorded) in [
        (
            "/p/root",
            "/p/root/dir/b.rs",
            Some(&b"fn b() {}"[..]),
            vec!["dir/b.rs"],
        ),
        (
            "/p/root/dir",
            "/p/root/ten.txt",
            Some(&b"0123456789"[..]),
            vec!["/p/root/ten.txt"],
        ),
        ("/p/root", "/p/root/missing", None, vec![]),
    ] {
        let read = Arc::new(Mutex::new(BTreeSet::new()));
        let source = RecordingSource {
            inner: &memory,
            root: PathBuf::from(root),
            read: Arc::clone(&read),
        };
        let result = source
            .read_file(Path::new(path), 100)
            .ok()
            .and_then(|read| read.bytes);
        assert_eq!(result.as_deref(), bytes, "bytes {path}");
        let expected: BTreeSet<String> = recorded.into_iter().map(String::from).collect();
        assert_eq!(*read.lock().unwrap(), expected, "recorded {path}");
    }
    let read = Arc::new(Mutex::new(BTreeSet::new()));
    let source = RecordingSource {
        inner: &memory,
        root: PathBuf::from("/p/root"),
        read: Arc::clone(&read),
    };
    let names: Vec<String> = source
        .list_directory(Path::new("/p/root/dir"))
        .expect("dir lists")
        .entries
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    assert_eq!(names, ["b.rs", "sub"]);
    assert!(read.lock().unwrap().is_empty());
}

#[test]
fn zut_recording_source_forwards_unnamed_paths() {
    let root = Path::new("/p");
    let fixture = FileSourceFixture::unnamed_contract();
    let memory = MemoryFileSource::from_fixture(root, &fixture, None, false);
    let read = Arc::new(Mutex::new(BTreeSet::new()));
    let source = RecordingSource {
        inner: &memory,
        root: PathBuf::from("/p"),
        read: Arc::clone(&read),
    };
    let paths = source.unnamed_paths(root).expect("unnamed paths list");
    assert!(paths.iter().all(|(_, path)| path.parent() == Some(root)));
    let mut names: Vec<&str> = paths.iter().map(|(e, _)| e.lossy_name.as_str()).collect();
    names.sort_unstable();
    let mut expected = [
        "\u{FFFD}source.rs",
        "\u{FFFD}\u{FFFD}pair.rs",
        "\u{FFFD}data.bin",
        "\u{FFFD}dir",
        "\u{FFFD}filelink",
        "\u{FFFD}srclink",
        "\u{FFFD}datalink.bin",
        "\u{FFFD}dirlink.d",
        "\u{FFFD}broken.rs",
        "\u{FFFD}loop.rs",
        "\u{FFFD}run",
        "\u{FFFD}readme",
    ];
    expected.sort_unstable();
    assert_eq!(names, expected);
    assert!(read.lock().unwrap().is_empty());
}
