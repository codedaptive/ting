// codechi:test rit
use super::client_key::client_key;
use ::repo_state::git::temp_dir;

// The folder part is None for the default folder (absent or blank), else the folder's name, trimmed (SPEC rule 39).
#[test]
fn a_path_that_does_not_exist_is_normalised_and_keyed_by_its_folder() {
    let rows: [(Option<&str>, Option<&str>); 4] =
        [(None, None), (Some("  "), None), (Some("cg-alt"), Some("cg-alt")), (Some(" cg-alt "), Some("cg-alt"))];
    for (folder, expected) in rows {
        assert_eq!(client_key("/x/./r/", folder), ("/x/r".to_string(), expected.map(str::to_string)), "{folder:?}");
    }
}

#[cfg(unix)]
#[test]
fn an_existing_path_is_its_real_path() {
    let dir = temp_dir("client-key");
    std::fs::create_dir(dir.join("real")).unwrap();
    std::os::unix::fs::symlink(dir.join("real"), dir.join("link")).unwrap();
    assert_eq!(client_key(&dir.join("link").to_string_lossy(), None).0, dir.join("real").to_string_lossy());
}
