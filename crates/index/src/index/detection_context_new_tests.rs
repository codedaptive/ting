// codechi:test zut
use std::path::Path;

use super::DetectionContext;
use ::resolve_base::context::ResolutionContext;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

#[test]
fn a_context_lists_the_scanned_files_and_answers_every_probe_from_its_source() {
    let root = Path::new("/nonexistent/detect-context-source");
    let fixture = FileSourceFixture {
        files: vec![
            ("Package.swift".into(), b"// dependency: vapor\n".to_vec()),
            ("Sources/App/main.swift".into(), b"func main() {}\n".to_vec()),
        ],
        links: vec![],
        dirs: vec!["Sources/Empty".into()],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    let source = MemoryFileSource::from_fixture(root, &fixture, None, false);
    let files = ["Sources/App/main.swift".to_string(), "Package.swift".to_string()];
    let context = DetectionContext::new(root, &files, &source);

    assert_eq!(context.get_all_files(), ["Sources/App/main.swift", "Package.swift"]);
    assert_eq!(context.framework_names(), (vec!["vapor".to_string()], false));
    let rows: [(&str, bool, Option<&str>, bool, bool, &[&str]); 4] = [
        ("Package.swift", true, Some("// dependency: vapor\n"), true, false, &[]),
        ("Sources", false, None, true, true, &["App", "Empty"]),
        ("missing", false, None, false, false, &[]),
        ("../detect-context-source/Package.swift", false, None, false, false, &[]),
    ];
    for (path, listed, text, exists, directory, children) in rows {
        assert_eq!(context.is_indexed_file(path), listed, "{path}");
        assert_eq!(context.read_file(path).as_deref(), text, "{path}");
        assert_eq!(context.file_exists(path), exists, "{path}");
        assert_eq!(context.is_directory(path), directory, "{path}");
        assert_eq!(context.list_directories(path), children, "{path}");
    }
}
