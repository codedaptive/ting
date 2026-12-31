// codechi:test zut
use super::MISSING_PROJECT_PATH_TEXT;

#[test]
fn is_the_exact_required_project_path_answer() {
    assert_eq!(
        MISSING_PROJECT_PATH_TEXT,
        "missing argument: root path to the code you wish to query"
    );
}
