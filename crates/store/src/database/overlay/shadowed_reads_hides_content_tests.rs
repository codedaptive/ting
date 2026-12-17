// codechi:test zit
use std::collections::{BTreeSet, HashSet};

use super::shadowed_reads::ShadowedReads;

#[test]
fn hides_content_only_at_shadowed_paths_that_are_not_stat_paths() {
    let paths = BTreeSet::from(["content.ts".to_string(), "stat.ts".to_string()]);
    let shadow = ShadowedReads::new(paths, Vec::new(), HashSet::new(), HashSet::new())
        .with_stat_paths(BTreeSet::from(["stat.ts".to_string()]));
    for (path, record, content) in [("content.ts", true, true), ("stat.ts", true, false), ("other.ts", false, false)] {
        assert_eq!(shadow.hides_path(path), record, "{path} record");
        assert_eq!(shadow.hides_content(path), content, "{path} content");
    }
}
