// codechi:test zit
use super::{GlobBranch, GlobEvent, GlobState};

#[test]
fn cargo_glob_assertion_events_carry_polarity_and_capture_state() {
    let event = GlobEvent::Assert(
        GlobBranch {
            state: GlobState {
                position: 2,
                captures: vec![Some((1, 2))],
            },
            todo: vec![],
        },
        false,
    );
    assert!(
        matches!(event, GlobEvent::Assert(branch, false) if branch.state.captures == [Some((1, 2))])
    );
}
