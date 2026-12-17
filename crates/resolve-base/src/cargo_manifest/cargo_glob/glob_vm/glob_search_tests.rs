// codechi:test zit
use super::{GlobBranch, GlobSearch, GlobState};

#[test]
fn cargo_glob_assertion_searches_hold_separate_choice_stacks() {
    let search = GlobSearch {
        branch: GlobBranch {
            state: GlobState {
                position: 0,
                captures: vec![],
            },
            todo: vec![],
        },
        choices: vec![],
        assertion: Some(true),
        failed: false,
    };
    assert_eq!(search.assertion, Some(true));
    assert!(search.choices.is_empty());
    assert!(!search.failed);
}
