// codechi:test zut
use super::build_failure_of;
use ::index::ProjectIndexError;
use ::store::StoreError;

#[test]
fn failure_keeps_the_classified_error_and_all_warnings() {
    for warnings in [vec![], vec!["first".to_owned(), "second".to_owned()]] {
        let error = ProjectIndexError { error: StoreError::ReadOnly, warnings: warnings.clone() };
        let failure = build_failure_of(&error);
        assert_eq!(failure.message, "the index was opened for reading; writes need the builder");
        assert_eq!(failure.warnings, warnings);
    }
}
