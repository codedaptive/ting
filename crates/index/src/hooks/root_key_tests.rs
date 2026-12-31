// codechi:test rit
use super::root_key::root_key;
use ::repo_state::git::temp_dir;
use std::path::Path;

fn slashed(path: &Path) -> String {
    let text = path.display().to_string();
    if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text
    }
}

#[test]
fn the_resolved_root_or_the_lexical_one() {
    let dir = temp_dir("root-key");
    assert_eq!(root_key(&dir), slashed(&dir));
    assert_eq!(root_key(&dir.join("missing")), slashed(&dir.join("missing")));
    #[cfg(unix)]
    {
        std::fs::create_dir(dir.join("real")).unwrap();
        std::os::unix::fs::symlink(dir.join("real"), dir.join("link")).unwrap();
        assert_eq!(root_key(&dir.join("link")), slashed(&dir.join("real")));
    }
}
