// codechi:test zut
use super::OpenProjects;

#[test]
fn the_table_is_shareable_between_session_threads() {
    fn assert_shared<T: Send + Sync>() {}
    assert_shared::<OpenProjects>();
}
