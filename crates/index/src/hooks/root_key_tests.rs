// codechi:test rit
use super::root_key::root_key;
use ::repo_state::git::temp_dir;

#[test]
fn the_resolved_root_or_the_lexical_one() {
    let dir = temp_dir("root-key");
    assert_eq!(root_key(&dir), dir.display().to_string());
    assert_eq!(root_key(&dir.join("missing")), dir.join("missing").display().to_string());
    #[cfg(unix)]
    {
        std::fs::create_dir(dir.join("real")).unwrap();
        std::os::unix::fs::symlink(dir.join("real"), dir.join("link")).unwrap();
        assert_eq!(root_key(&dir.join("link")), dir.join("real").display().to_string());
    }
}
