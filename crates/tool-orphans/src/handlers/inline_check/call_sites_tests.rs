// codechi:test zit
use super::call_sites::call_sites;
use crate::orphans::references::Place;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::tool_support::folder::SparseTop;
use ::tool_support::project::test_project::TestProject;
use std::sync::Arc;

#[test]
fn call_sites_reads_memory_arguments_unless_membership_is_unknown() {
    let source = "use crate::def::add;\npub fn caller() { add(1, 2); }\n";
    for (top, expected) in [(SparseTop::Held, false), (SparseTop::Unknown, true)] {
        let fixture_project = TestProject::new("call-sites-memory", &[("src/caller.rs", Language::Rust, 1)], false);
        let mut fixture = FileSourceFixture::contract();
        fixture.files = vec![("src/caller.rs".into(), source.as_bytes().to_vec())];
        let files = MemoryFileSource::from_fixture(fixture_project.root(), &fixture, None, false);
        let project = fixture_project.open().with_file_source(Arc::new(files));
        let place = Place { file: "src/caller.rs".into(), line: 2, col: 18, end_col: 21, kind: "use", verified: false, name_only: true, call: true };
        let answer = call_sites(&project, &top, &[&place]);
        assert_eq!(answer, vec![(&place, expected)], "{top:?}");
    }
}
