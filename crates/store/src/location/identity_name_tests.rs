use std::path::Path;

use super::IdentityName;

#[test]
fn only_identity_names_require_a_record() {
    for path in [
        format!("graphs/{}.db", "a".repeat(63)),
        format!("graphs/{}.db", "A".repeat(64)),
        format!("other/{}.db", "a".repeat(64)),
        "repo/index/ccting-own-+3.db".into(),
        "repo/index/ccting-own-03.db".into(),
        "repo/index/ccting-own-00.db".into(),
        "repo/index/ccting-own-18446744073709551616.db".into(),
        "repo/index/ccting-own-3.db-wal".into(),
    ] {
        assert!(IdentityName::of(Path::new(&path)).is_none(), "{path}");
    }
    assert!(matches!(
        IdentityName::of(Path::new("repo/index/ccting-own-3.db")),
        Some(IdentityName::Own(own)) if own.generation == 3 && own.index_folder == "index"
    ));
}
