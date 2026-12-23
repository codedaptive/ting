// codechi:test zut
use std::path::{Path, PathBuf};

use super::lineage_event_matches::lineage_event_matches;

#[test]
fn matches_only_targets_and_their_descendants() {
    let targets = [PathBuf::from("/r/.git/HEAD"), PathBuf::from("/r/.git/refs/heads")];
    for (event, expected) in [
        ("/r/.git/HEAD", true),
        ("/r/.git/HEAD.lock", false),
        ("/r/.git/refs/heads", true),
        ("/r/.git/refs/heads/main", true),
        ("/r/.git/refs/heads/topic/one", true),
        ("/r/.git/index", false),
        ("/r/src/a.rs", false),
    ] {
        assert_eq!(lineage_event_matches(&targets, Path::new(event)), expected, "{event}");
    }
}
