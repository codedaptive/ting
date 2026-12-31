// codechi:test rit
use super::root_key::root_key;
use ::repo_state::git::temp_dir;

#[test]
fn every_spelling_of_a_root_has_one_key() {
    let dir = temp_dir("root-key");
    let real = dir.join("real");
    std::fs::create_dir_all(real.join("sub")).unwrap();
    let key = root_key(&real);
    assert_eq!(key, real.to_string_lossy());
    assert_eq!(root_key(&real.join("sub").join("..")), key);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&real, dir.join("link")).unwrap();
        assert_eq!(root_key(&dir.join("link")), key);
    }
}
