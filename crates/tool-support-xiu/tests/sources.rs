use project_fake::FakeProject;
use source_data::MAX_SOURCE_FILE_SIZE_BYTES;
use tool_support_xiu::{files_json, id_file, indexes_path, source_file::SourceFile};

#[test]
fn raw_source() {
    let mut project = FakeProject::new("/repo");
    project.put("src/unit.rs", [0xff, 0]);
    project.sources.symlink("/repo/alias.rs", "/repo/src/unit.rs");
    let got = SourceFile::read(&project, "alias.rs").unwrap();
    assert_eq!(got.path, project.root.join("src/unit.rs"));
    assert_eq!(got.key, "src/unit.rs");
    assert_eq!(got.bytes, [0xff, 0]);
    let data = vec![42; MAX_SOURCE_FILE_SIZE_BYTES as usize + 1];
    project.put("large.rs", &data);
    assert_eq!(SourceFile::read(&project, "/repo/large.rs").unwrap().bytes, data);
}

#[test]
fn refusals() {
    let mut project = FakeProject::new("/repo");
    project.put("src/a.rs", "inside");
    project.sources.insert("/outside", "outside", 1);
    project.sources.symlink("/repo/link", "/outside");
    project.sources.symlink("/repo/broken", "/missing");
    for path in ["src", "../outside", "/outside", "missing", "link", "broken"] {
        assert!(SourceFile::read(&project, path).is_none(), "{path}");
        assert!(files_json(&project, &[path])[0]["hash"].is_null(), "{path}");
    }
}

#[test]
fn source_scope() {
    let mut project = FakeProject::new("/repo");
    project.put(".gitignore", "ignored/\n");
    project.put("src/a.rs", "source");
    project.put("ignored/a.rs", "ignored");
    for file in ["src/a.rs", "src/new.rs"] {
        assert!(indexes_path(&project, file));
    }
    for file in ["ignored/a.rs", "ignored/new.rs", "missing.txt"] {
        assert!(!indexes_path(&project, file));
    }
    assert!(id_file(&project, "src/a.rs::a").is_some());
    for id in ["./src/a.rs::a", "/repo/src/a.rs::a", "src/new.rs::a"] {
        assert!(id_file(&project, id).is_none());
    }
}
