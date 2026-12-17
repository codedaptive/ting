// codechi:test zit
use crate::project::test_project::TestProject;

use super::unlinked_reference_sites::unlinked_reference_sites;

#[test]
fn rit_unlinked_empty_names_succeed_when_store_reads_fail() {
    let fixture = TestProject::with_rows("unlinked-empty-broken", &[], &[], &[], false);
    let project = fixture.open();
    let db = ::store::location::database_path(fixture.root());
    let connection = rusqlite::Connection::open(db).unwrap();
    connection.execute("DROP TABLE unresolved_refs", []).unwrap();

    assert_eq!(unlinked_reference_sites(&project, &[]).unwrap(), vec![]);
    assert!(unlinked_reference_sites(&project, &["x"]).is_err());
}
