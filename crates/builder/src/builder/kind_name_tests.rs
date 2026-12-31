// codechi:test zit
use super::kind_name::kind_name;
use crate::JobKind;

#[test]
fn a_kind_is_named_as_the_queue_file_writes_it() {
    assert_eq!(kind_name(JobKind::ColdBuild), "cold-build");
    assert_eq!(kind_name(JobKind::WatchSync), "watch-sync");
    assert_eq!(kind_name(JobKind::Housekeeping), "housekeeping");
}
