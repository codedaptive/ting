// codechi:test zut
//! A thread outside every run scope is in no run.

use super::current_run::current_run;

#[test]
fn a_thread_outside_every_scope_is_in_no_run() {
    assert_eq!(current_run(), None);
}
