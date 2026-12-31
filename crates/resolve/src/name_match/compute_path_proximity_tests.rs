// codechi:test zut
//! `compute_path_proximity` splits the first path and scores the second.

use super::compute_path_proximity::compute_path_proximity;

#[test]
fn scores_two_paths() {
    assert_eq!(compute_path_proximity("a/b/x.py", "a/b/y.py"), 30);
    assert_eq!(compute_path_proximity("a/b/x.py", "c/y.py"), 0);
}
