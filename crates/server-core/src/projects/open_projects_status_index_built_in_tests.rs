// codechi:test zut
use super::{open_fake_project, OpenProjects};
use ::store::StoreError;
use std::path::Path;
use std::sync::Arc;

#[test]
fn status_index_built_in_takes_the_status_check_then_the_built_check_then_the_store() {
    let root = Path::new("/nonexistent/status-index-built-in");
    for (case, status, built, expected) in [
        ("the status check wins over the built check", Some(Ok(false)), Some(true), Some(false)),
        ("the status check's error passes through", Some(Err(())), Some(true), None),
        ("the built check without a status check", None, Some(true), Some(true)),
        ("neither check and no database", None, None, Some(false)),
    ] {
        let mut projects = OpenProjects::new(open_fake_project(), None);
        if let Some(answer) = status {
            projects = projects.with_status_built_check(Arc::new(move |_, _| answer.map_err(|()| StoreError::ReadOnly)));
        }
        if let Some(answer) = built {
            projects = projects.with_built_check(Arc::new(move |_, _| answer));
        }
        match (projects.status_index_built_in(root, None), expected) {
            (Ok(answer), Some(expected)) => assert_eq!(answer, expected, "{case}"),
            (Err(StoreError::ReadOnly), None) => {}
            (answer, _) => panic!("{case}: {answer:?}"),
        }
    }
}
