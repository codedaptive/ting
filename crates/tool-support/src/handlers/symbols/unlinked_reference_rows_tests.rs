// codechi:test zit
use crate::project::test_project::TestProject;

use super::unlinked_reference_rows::unlinked_reference_rows;

#[test]
fn zit_unlinked_rows_empty_names_succeed_when_store_reads_fail() {
    let fixture = TestProject::with_rows("unlinked-empty-broken", &[], &[], &[], false);
    let project = fixture.open();
    let db = ::store::location::database_path(fixture.root());
    let connection = rusqlite::Connection::open(db).unwrap();
    connection.execute("DROP TABLE unresolved_refs", []).unwrap();

    assert_eq!(unlinked_reference_rows(&project, &[]).unwrap(), vec![]);
    assert!(unlinked_reference_rows(&project, &["x"]).is_err());
}
