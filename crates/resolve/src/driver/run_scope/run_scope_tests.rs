// codechi:test zit
//! A run scope puts the thread in its run, nests, and restores the run before it.

use super::current_run::current_run;
use super::run_scope::RunScope;

#[test]
fn a_scope_enters_its_run_nests_and_restores() {
    {
        let _outer = RunScope::enter(7);
        assert_eq!(current_run(), Some(7), "outer");
        {
            let _inner = RunScope::enter(9);
            assert_eq!(current_run(), Some(9), "inner");
        }
        assert_eq!(current_run(), Some(7), "outer restored");
    }
    assert_eq!(current_run(), None, "no run restored");
}
