// codechi:test zit
use super::{GlobBranch, GlobState, GlobStep};

#[test]
fn cargo_glob_backtracking_branches_copy_capture_state() {
    let branch = GlobBranch {
        state: GlobState {
            position: 1,
            captures: vec![Some((0, 1))],
        },
        todo: vec![GlobStep::Save(0, 0)],
    };
    let mut choice = branch.clone();
    choice.state.captures[0] = None;
    choice.todo.clear();
    assert_eq!(branch.state.captures, [Some((0, 1))]);
    assert_eq!(branch.todo.len(), 1);
}
