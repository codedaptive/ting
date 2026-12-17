// codechi:test zit
use super::{grep_options::GrepOptions, search_stage::search_stage};
use crate::project::test_project::TestProject;
use ::shared::Language;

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
    let (raw, ranks) = search_stage(&p.open(), "needle", &GrepOptions::default()).unwrap();
    assert_eq!(raw.files_searched, 2);
    assert_eq!(raw.truncated.files, 2);
    assert!(raw.hits.is_empty());
    assert!(ranks["a"] < ranks["b"]);
}
