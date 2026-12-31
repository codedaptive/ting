// codechi:test rit
use std::path::PathBuf;
use std::time::Duration;

use super::watcher_test_support::state_for;
use ::repo_state::git::temp_dir;

#[test]
fn maps_a_link_targets_real_paths_back_through_the_link() {
    let root = temp_dir("logical");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    state.watched.insert(root.join("ext"), PathBuf::from("/elsewhere/lib"));
    state.watched.insert(root.join("ext/deep"), PathBuf::from("/elsewhere/lib/inner"));
    assert_eq!(state.logical_path(&root.join("a.rs")), Some(root.join("a.rs")));
    assert_eq!(state.logical_path(&PathBuf::from("/elsewhere/lib/x.rs")), Some(root.join("ext/x.rs")));
    assert_eq!(state.logical_path(&PathBuf::from("/elsewhere/lib/inner/y.rs")), Some(root.join("ext/deep/y.rs")));
    assert_eq!(state.logical_path(&PathBuf::from("/unrelated/z.rs")), None);
}
