use tool_protocol::ProjectHandle;
use ::shared::Language;

use crate::test_project::TestProject;
use tool_support_project::stat_index::stat_index;

#[test]
fn is_the_stat_taken_before_the_open_and_stays_while_the_files_change() {
    let project = TestProject::new("opened-stat", &[("a.rs", Language::Rust, 1)], false);
    let before = stat_index(
        &project.root().join(::store::location::DEFAULT_INDEX_DIR).join(::store::location::DATABASE_FILENAME),
    );
    let opened = project.open();
    let at_open = opened.opened_stat();
    assert_eq!(at_open, before);
    std::fs::write(
        project
            .root()
            .join(::store::location::DEFAULT_INDEX_DIR)
            .join(format!("{}-wal", ::store::location::DATABASE_FILENAME)),
        b"grown",
    )
    .unwrap();
    assert_eq!(opened.opened_stat(), at_open);
    assert_ne!(stat_index(opened.db_path()), at_open);
}
