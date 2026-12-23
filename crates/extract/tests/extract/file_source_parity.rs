// codechi:test zit
use std::path::Path;

use shared::test_support::{FileSourceFixture, MemoryFileSource, TempDir};
use shared::FileSource;
use source_files::test_support::NoRepository;
use source_files::{
    detect_language_with, indexed_text, load_scan_config_with, read_bounded_source_with,
    scan_directory_with, DiskFileSource,
};

use crate::golden_case::canon;

#[test]
fn extraction_matches_between_memory_and_disk_file_sources() {
    let fixture = FileSourceFixture {
        files: [
            (".gitignore", "ignored.rs\n"),
            ("ccting.json", "{\"exclude\":[\"skip/\"]}"),
            ("ignored.rs", "fn ignored() {}\n"),
            ("notes.txt", "not source\n"),
            ("skip/hidden.py", "def hidden(): pass\n"),
            ("src/.gitignore", "ignored.ts\n"),
            ("src/ignored.ts", "function ignored() {}\n"),
            ("src/main.rs", "fn greet() {}\nfn main() { greet(); }\n"),
            ("src/nested/app.ts", "function greet() {}\ngreet();\n"),
            ("src/nested/app.py", "def greet():\n    pass\n\ngreet()\n"),
        ]
        .into_iter()
        .map(|(path, text)| (path.to_owned(), text.as_bytes().to_vec()))
        .collect(),
        links: vec![],
        dirs: vec!["empty".into()],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    let disk_root = TempDir::new("file-source-parity");
    for dir in &fixture.dirs {
        std::fs::create_dir_all(disk_root.path.join(dir)).unwrap();
    }
    for (path, bytes) in &fixture.files {
        let path = disk_root.path.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    let memory_root = Path::new("/nonexistent-tessera-parity/root");
    let memory = MemoryFileSource::from_fixture(memory_root, &fixture, None, true);
    let disk = DiskFileSource;
    let scan = |vcs: &dyn shared::git::Vcs, files: &dyn FileSource, root: &Path| {
        let config = load_scan_config_with(files, root);
        let mut paths = scan_directory_with(vcs, files, root, &config, None, None);
        paths.sort();
        (config, paths)
    };
    let (disk_config, disk_paths) = scan(&NoRepository, &disk, &disk_root.path);
    let (memory_config, memory_paths) = scan(&NoRepository, &memory, memory_root);
    assert_eq!(disk_paths, ["src/main.rs", "src/nested/app.py", "src/nested/app.ts"]);
    assert_eq!(memory_paths, disk_paths);

    for path in &disk_paths {
        let disk_text = indexed_text(path, &read_bounded_source_with(&disk, &disk_root.path.join(path)).unwrap()).unwrap();
        let memory_text = indexed_text(path, &read_bounded_source_with(&memory, &memory_root.join(path)).unwrap()).unwrap();
        let disk_language = detect_language_with(
            &disk, path, Some(&disk_text), Some(&disk_config.overrides), Some(&disk_root.path),
        );
        let memory_language = detect_language_with(
            &memory, path, Some(&memory_text), Some(&memory_config.overrides), Some(memory_root),
        );
        assert_eq!(memory_language, disk_language, "{path}");
        let disk_result = extract::extract_file(path, &disk_text, disk_language).unwrap();
        let memory_result = extract::extract_file(path, &memory_text, memory_language).unwrap();
        assert_eq!(canon(&memory_result), canon(&disk_result), "{path}");
    }
}
