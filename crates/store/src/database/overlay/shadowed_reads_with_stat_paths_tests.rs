// codechi:test zit
use std::collections::BTreeSet;

use super::shadowed_reads_fixture_tests::shadow;

#[test]
fn sets_the_stat_paths_and_keeps_the_rest() {
    let shadow = shadow().with_stat_paths(BTreeSet::from(["gone.ts".to_string()]));
    assert_eq!(shadow.stat_paths.iter().map(String::as_str).collect::<Vec<_>>(), ["gone.ts"]);
    assert_eq!(shadow.paths.iter().map(String::as_str).collect::<Vec<_>>(), ["gone.ts"]);
    assert!(shadow.hides_node("gone") && shadow.replaces_node("moved"));
}
