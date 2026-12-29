// codechi:test zit
use super::{grep_options::GrepOptions, search_stage::search_stage};
use crate::folder::sparse_top_of;
use crate::project::test_project::TestProject;
use ::shared::git::default_vcs;
use ::shared::Language;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use std::sync::Arc;

#[test]
fn rit_stage_returns_ranks_for_focused_files_even_when_none_are_readable() {
    let p = TestProject::new(
        "grep-stage",
        &[
            ("b", Language::Typescript, 0),
            ("a", Language::Typescript, 0),
        ],
        false,
    );
    let top = sparse_top_of(&default_vcs(), p.root());
    let (raw, ranks) = search_stage(&p.open(), &top, "needle", &GrepOptions::default()).unwrap();
    assert_eq!(raw.files_searched, 2);
    assert_eq!(raw.truncated.files, 2);
    assert!(raw.hits.is_empty());
    assert!(ranks["a"] < ranks["b"]);
}

#[test]
fn search_stage_finds_a_hit_in_memory_bytes() {
    let project = TestProject::new("grep-memory", &[("a.rs", Language::Rust, 1)], false);
    std::fs::write(project.root().join("a.rs"), b"disk text\n").unwrap();
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("a.rs".into(), b"memory needle here\n".to_vec()));
    let files = MemoryFileSource::from_fixture(project.root(), &fixture, None, false);
    let opened = project.open().with_file_source(Arc::new(files));
    let top = sparse_top_of(&default_vcs(), project.root());
    let (result, _) = search_stage(&opened, &top, "needle", &GrepOptions::default()).unwrap();
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "a.rs");
    assert_eq!(result.hits[0].text, "memory needle here");
    assert_eq!(result.hits[0].line, 1);
}

#[test]
fn search_stage_reads_a_path_only_the_file_source_holds() {
    let project = TestProject::new("grep-memory-only", &[("outside/b.rs", Language::Rust, 1)], false);
    assert!(!project.root().join("outside/b.rs").exists());
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("outside/b.rs".into(), b"pub fn beta() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(project.root(), &fixture, None, false);
    let opened = project.open().with_file_source(Arc::new(files));
    let top = sparse_top_of(&default_vcs(), project.root());
    let (result, _) = search_stage(&opened, &top, "beta", &GrepOptions::default()).unwrap();
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "outside/b.rs");
    assert_eq!(result.hits[0].line, 1);
    assert_eq!(result.truncated.files, 0);
}
