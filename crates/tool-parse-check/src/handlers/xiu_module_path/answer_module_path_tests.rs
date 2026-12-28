// codechi:test zit
use super::answer_module_path;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::tool_support::project::test_project::TestProject;
use serde_json::{json, Value};
use std::sync::Arc;

#[test]
fn answer_module_path_reads_memory_bytes() {
    for (file, source, hash) in [("a.rs", "fn a() {}\n", "509a0a5b5ce4e59f5039e30a39324342d7a161296bb8eba761983faaeebf6efd")] {
        let fixture_project = TestProject::new("module-memory", &[(file, Language::Rust, 1)], false);
        let mut fixture = FileSourceFixture::contract();
        fixture.files = vec![(file.into(), source.as_bytes().to_vec())];
        let files = MemoryFileSource::from_fixture(fixture_project.root(), &fixture, None, false);
        let project = fixture_project.open().with_file_source(Arc::new(files));
        let args = json!({"file": file, "language": "rust"});
        let response = answer_module_path(&project, args.as_object().unwrap(), None);
        let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
        assert_eq!(answer["hash"], hash, "{file}: {answer}");
    }
}

#[test]
fn answer_module_path_reads_module_declarations_from_memory() {
    let fixture_project = TestProject::new(
        "module-path-memory",
        &[("src/lib.rs", Language::Rust, 1), ("src/a.rs", Language::Rust, 1)],
        false,
    );
    let mut fixture = FileSourceFixture::contract();
    fixture.files = vec![
        ("Cargo.toml".into(), b"[package]\nname = \"my-lib\"\nversion = \"0.1.0\"\n".to_vec()),
        ("src/lib.rs".into(), b"mod a;\n".to_vec()),
        ("src/a.rs".into(), b"fn a() {}\n".to_vec()),
    ];
    assert!(!fixture_project.root().join("src/lib.rs").exists());
    assert!(!fixture_project.root().join("src/a.rs").exists());
    let files = MemoryFileSource::from_fixture(fixture_project.root(), &fixture, None, false);
    let project = fixture_project.open().with_file_source(Arc::new(files));
    for (file, expected) in [("src/a.rs", "crate::a")] {
        let args = json!({"file": file, "language": "rust"});
        let response = answer_module_path(&project, args.as_object().unwrap(), None);
        let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
        assert_eq!(answer["module_path"], expected, "{file}: {answer}");
    }
}
