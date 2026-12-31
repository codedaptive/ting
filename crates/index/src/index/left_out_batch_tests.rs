// codechi:test zut
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::left_out_batch::LeftOutBatch;
use ::shared::{DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};

#[derive(Default)]
struct CountingSource(Mutex<Vec<(Vec<PathBuf>, u64)>>, Mutex<Vec<PathBuf>>);

impl FileSource for CountingSource {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        self.0.lock().unwrap().push((requests.iter().map(|r| r.path.clone()).collect(), limit));
        requests.iter().map(|r| {
            let bytes = r.path.file_name().unwrap().to_str().unwrap().as_bytes().to_vec();
            let size = u64::try_from(bytes.len()).unwrap();
            Ok(FileRead { path: r.path.clone(), size, modified_at: None, bytes: (size <= limit).then_some(bytes) })
        }).collect()
    }
    fn list_directory(&self, _: &Path) -> Result<DirListing, FileSourceError> { unimplemented!() }
    fn unnamed_paths(&self, _: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> { unimplemented!() }
    fn is_dir(&self, _: &Path) -> bool { false }
    fn dir_state(&self, path: &Path) -> DirState {
        self.1.lock().unwrap().push(path.to_path_buf());
        DirState::NotRead
    }
    fn canonicalize(&self, _: &Path) -> Result<PathBuf, FileSourceError> { unimplemented!() }
    fn metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { unimplemented!() }
    fn symlink_metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { unimplemented!() }
    fn read_link(&self, _: &Path) -> Result<PathBuf, FileSourceError> { unimplemented!() }
}

#[test]
fn dir_state_forwards_unread_path_without_reading_windows() {
    let inner = CountingSource::default();
    let path = Path::new("/unread.swift");
    let batch = LeftOutBatch::new(&inner, vec![path.to_path_buf(), PathBuf::from("/other.swift")], 2);

    let state = batch.dir_state(path);

    assert_eq!(*inner.1.lock().unwrap(), vec![PathBuf::from("/unread.swift")]);
    assert!(inner.0.lock().unwrap().is_empty());
    assert_eq!(state, DirState::NotRead);
}

#[test]
fn left_out_batch_reads_windows() {
    type Step = (&'static str, u64, Option<&'static [u8]>, u64, usize);
    type Row = (&'static str, Vec<&'static str>, usize, Vec<Step>, Vec<(Vec<&'static str>, u64)>);
    let rows: Vec<Row> = vec![
        ("ten in order", vec!["/0.swift", "/1.swift", "/2.swift", "/3.swift", "/4.swift", "/5.swift", "/6.swift", "/7.swift", "/8.swift", "/9.swift"], 4,
         vec![("/0.swift", 64, Some(b"0.swift"), 7, 1), ("/1.swift", 64, Some(b"1.swift"), 7, 1), ("/2.swift", 64, Some(b"2.swift"), 7, 1), ("/3.swift", 64, Some(b"3.swift"), 7, 1), ("/4.swift", 64, Some(b"4.swift"), 7, 2), ("/5.swift", 64, Some(b"5.swift"), 7, 2), ("/6.swift", 64, Some(b"6.swift"), 7, 2), ("/7.swift", 64, Some(b"7.swift"), 7, 2), ("/8.swift", 64, Some(b"8.swift"), 7, 3), ("/9.swift", 64, Some(b"9.swift"), 7, 3)],
         vec![(vec!["/0.swift", "/1.swift", "/2.swift", "/3.swift"], 64), (vec!["/4.swift", "/5.swift", "/6.swift", "/7.swift"], 64), (vec!["/8.swift", "/9.swift"], 64)]),
        ("held and repeat", vec!["/a.swift", "/b.swift"], 4,
         vec![("/held.swift", 64, Some(b"held.swift"), 10, 1), ("/a.swift", 64, Some(b"a.swift"), 7, 2), ("/a.swift", 64, Some(b"a.swift"), 7, 2)],
         vec![(vec!["/held.swift"], 64), (vec!["/a.swift", "/b.swift"], 64)]),
        ("different limit", vec!["/a.swift", "/b.swift"], 4,
         vec![("/a.swift", 64, Some(b"a.swift"), 7, 1), ("/a.swift", 3, None, 7, 2)],
         vec![(vec!["/a.swift", "/b.swift"], 64), (vec!["/a.swift"], 3)]),
        ("over limit", vec!["/a.swift", "/b.swift"], 4,
         vec![("/b.swift", 3, None, 7, 1)], vec![(vec!["/a.swift", "/b.swift"], 3)]),
        ("interleaved extensions", vec!["/a.swift", "/a.json", "/b.swift", "/b.json"], 2,
         vec![("/a.swift", 64, Some(b"a.swift"), 7, 1), ("/b.swift", 64, Some(b"b.swift"), 7, 1), ("/a.json", 64, Some(b"a.json"), 6, 2), ("/b.json", 64, Some(b"b.json"), 6, 2)],
         vec![(vec!["/a.swift", "/b.swift"], 64), (vec!["/a.json", "/b.json"], 64)]),
    ];
    for (name, paths, chunk, steps, expected) in rows {
        let inner = CountingSource::default();
        let batch = LeftOutBatch::new(&inner, paths.into_iter().map(PathBuf::from).collect(), chunk);
        for (path, limit, bytes, size, count) in steps {
            let actual = batch.read_file(Path::new(path), limit).unwrap();
            assert_eq!((actual.path, actual.size, actual.bytes), (PathBuf::from(path), size, bytes.map(<[u8]>::to_vec)), "{name}");
            assert_eq!(inner.0.lock().unwrap().len(), count, "{name}");
        }
        let calls = inner.0.lock().unwrap();
        let expected: Vec<_> = expected.into_iter().map(|(paths, limit)| (paths.into_iter().map(PathBuf::from).collect(), limit)).collect();
        assert_eq!(*calls, expected, "{name}");
    }
}
