// codechi:test zit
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

#[cfg(windows)]
#[test]
fn identity_name_uses_standard_windows_folder() {
    let dir = crate::test_dir::TestDir::new("identity-name-standard-windows-folder");
    let repo = dir.join("repo");
    std::fs::create_dir_all(repo.join("index")).unwrap();
    let expected_path = repo.to_str().unwrap();
    let expected = expected_path.strip_prefix(r"\\?\").unwrap();
    let Some(IdentityName::Own(own)) = IdentityName::of(&repo.join("index").join("ccting-own-3.db")) else {
        panic!("expected an Own identity");
    };
    assert!(!own.folder.starts_with(r"\\?\"), "{}", own.folder);
    assert_eq!(own.folder, expected);
}
