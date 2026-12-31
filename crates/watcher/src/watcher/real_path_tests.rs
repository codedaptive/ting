// codechi:test zut
use super::real_path;
use std::fs;
use std::io::ErrorKind;

#[test]
fn resolves_links_before_parent_components_and_preserves_errors() {
    let base = ::repo_state::git::temp_dir("real-path");
    let a = base.join("a");
    fs::create_dir(&a).unwrap();
    #[cfg(unix)]
    {
        fs::create_dir(a.join("b")).unwrap();
        fs::create_dir(base.join("x")).unwrap();
        std::os::unix::fs::symlink(a.join("b"), base.join("x/link")).unwrap();
    }
    #[cfg(windows)]
    let a = std::path::PathBuf::from(a.to_str().unwrap().trim_start_matches(r"\\?\"));
    for (path, expected) in [
        (base.join("a"), Ok(a.clone())),
        #[cfg(unix)]
        (base.join("x/link/.."), Ok(a)),
        (base.join("missing"), Err(ErrorKind::NotFound)),
    ] {
        assert_eq!(real_path(&path).map_err(|e| e.kind()), expected, "{}", path.display());
    }
}
