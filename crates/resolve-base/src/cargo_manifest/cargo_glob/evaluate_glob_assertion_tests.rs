// codechi:test zit
use super::{evaluate_glob_assertion, GlobNode};

#[test]
fn cargo_glob_javascript_dot_guard_excludes_all_line_terminators() {
    // constants.js 16: ONE_CHAR=(?=.), without Unicode or dotAll flags.
    for unit in [10, 13, 0x2028, 0x2029] {
        assert!(!evaluate_glob_assertion(&GlobNode::NonEmpty, &[unit], 0));
    }
    assert!(evaluate_glob_assertion(&GlobNode::NonEmpty, &[97], 0));
}
