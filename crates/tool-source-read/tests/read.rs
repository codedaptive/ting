use shared::test_support::TempDir;
use source_data::{BoundedSource, SourceStat};
use std::io;
use tool_source_read::{bytes, on_disk};

#[test]
fn raw_source() {
    let tmp = TempDir::new("raw-source");
    let path = tmp.join("unit.rs");
    std::fs::write(&path, "on disk").unwrap();
    let missing = bytes(|_| Err(io::ErrorKind::NotFound.into()), &path).unwrap_err();
    assert_eq!(missing.kind(), io::ErrorKind::NotFound);
    let read = |file: &std::path::Path| {
        assert_eq!(file, path);
        Ok(BoundedSource {
            stat: SourceStat { size: 2, modified_at: 1 },
            bytes: Some(vec![0xff, 0]),
        })
    };
    let got = on_disk(read, &tmp.path, "unit.rs", |root, path| {
        Some(path.strip_prefix(root).ok()?.to_str()?.into())
    }).unwrap();
    assert_eq!(got, (path, "unit.rs".into(), vec![0xff, 0]));
}

#[test]
fn large_file() {
    let tmp = TempDir::new("raw-oversize");
    let path = tmp.join("large.rs");
    let data = vec![42; source_data::MAX_SOURCE_FILE_SIZE_BYTES as usize + 1];
    std::fs::write(&path, &data).unwrap();
    let oversized = BoundedSource {
        stat: SourceStat { size: data.len() as u64, modified_at: 1 }, bytes: None,
    };
    assert_eq!(bytes(|_| Ok(oversized), &path).unwrap(), data);
}

#[test]
fn refusals() {
    let tmp = TempDir::new("raw-outside");
    let dir = tmp.join("inside");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(tmp.join("outside"), "outside").unwrap();
    std::fs::write(dir.join("file"), "file").unwrap();
    let unexpected = |_: &std::path::Path| panic!("read a refused source");
    for file in [".", "../outside", "missing"] {
        assert!(on_disk(unexpected, &dir, file, |_, _| panic!("uncontained")).is_none());
    }
    assert!(on_disk(unexpected, &dir, "file", |_, _| None).is_none());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(tmp.join("outside"), dir.join("link")).unwrap();
        assert!(on_disk(unexpected, &dir, "link", |_, _| panic!("escaped")).is_none());
    }
}
