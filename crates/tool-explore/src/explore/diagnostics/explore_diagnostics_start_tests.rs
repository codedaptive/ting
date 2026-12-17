// codechi:test zit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
use super::*;
#[test]
fn contract() {
    assert!(
        ExploreDiagnostics::start(None, "q", "/r", get_explore_output_budget(0), 4, 0).is_none()
    );
}
