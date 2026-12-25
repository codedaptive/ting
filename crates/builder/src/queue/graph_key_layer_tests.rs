// codechi:test zut
use std::collections::HashSet;

use super::GraphKey;

fn key(repository: &str, commit: &str, parent: Option<&str>, scope_digest: &str) -> GraphKey {
    GraphKey {
        repository: repository.into(),
        commit: commit.into(),
        parent: parent.map(str::to_owned),
        scope_digest: scope_digest.into(),
    }
}

#[test]
fn distinct_keys_name_distinct_layers() {
    let keys = [
        key("/repo", "c1", None, "s"),
        key("/repo", "c1", Some(""), "s"),
        key("/repo", "c1", Some("p"), "s"),
        key("/repo", "c2", None, "s"),
        key("/repo", "c1", None, "t"),
        key("/other", "c1", None, "s"),
        key("/repoc", "1", None, "s"),
        key("/repo", "c", Some("1"), "s"),
        key("", "", None, ""),
    ];
    let layers: HashSet<String> = keys.iter().map(GraphKey::layer).collect();
    assert_eq!(layers.len(), keys.len(), "{layers:?}");
}
