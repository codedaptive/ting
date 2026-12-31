// codechi:test rit
use super::check_paths::check_paths;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::tool_support::text_search::RawHit;
use ::tool_support::project::test_project::TestProject;

#[test]
fn rit_missing_held_rows_are_changed_left_out_paths_never_and_line_only_languages_are_recorded() {
    let p = TestProject::new(
        "grep-check-paths",
        &[("component.vue", Language::Vue, 0)],
        false,
    );
    std::fs::write(p.root().join("component.vue"), "content").unwrap();
    let hits = ["missing", "left/missing", "component.vue"].map(|path| RawHit {
        path: path.into(),
        line: 1,
        text: "a".into(),
        cut_surrogate: None,
        column: None,
    });
    let project = p.open();
    let checks = check_paths(project.graph().store(), &::source_files::DiskFileSource, p.root(), &hits, &|path: &str| {
        !path.starts_with("left/")
    })
    .unwrap();
    assert!(checks.changed.contains("missing"));
    assert!(!checks.changed.contains("left/missing"));
    assert!(checks.line_only.contains("component.vue"));
}

#[test]
fn check_paths_reads_through_the_file_source() {
    let mut row = ::tool_support::project::test_project::file_record("a.rs", Language::Rust, 0);
    row.content_hash = ::source_files::hash_content("hello");
    let p = TestProject::with_rows("grep-check-memory", &[], &[], &[row], false);
    assert!(!p.root().join("a.rs").exists());
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("a.rs".into(), b"hello".to_vec()));
    let files = MemoryFileSource::from_fixture(p.root(), &fixture, None, false);
    let hits = [RawHit {
        path: "a.rs".into(),
        line: 1,
        text: "hello".into(),
        cut_surrogate: None,
        column: None,
    }];
    let project = p.open();
    let sources: [(&dyn ::shared::FileSource, bool); 2] = [
        (&files, false),
        (&::source_files::DiskFileSource, true),
    ];
    for (source, expected) in sources {
        let checks = check_paths(project.graph().store(), source, p.root(), &hits, &|_| true).unwrap();
        assert_eq!(checks.changed.contains("a.rs"), expected);
    }
}
