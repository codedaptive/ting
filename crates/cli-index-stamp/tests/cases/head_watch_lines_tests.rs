use std::path::{Path, PathBuf};

use cli_index_stamp::head_watch_lines;

#[test]
fn zut_head_watch_lines_watches_the_roots_files_or_warns_with_the_cause() {
    let root_ok = |_: &Path| Ok::<_, String>(PathBuf::from("/repo"));
    let root_err = |_: &Path| Err::<PathBuf, _>("not a working copy".to_string());
    let paths_of_repo_only = |root: &Path| {
        if root != Path::new("/repo") {
            return Err("no .git of its own".to_string());
        }
        Ok(vec![PathBuf::from("/repo/.git/HEAD"), PathBuf::from("/repo/.git/refs/heads/main")])
    };
    let paths_err = |_: &Path| Err::<Vec<PathBuf>, _>("reftable missing".to_string());
    let dir = Path::new("/repo/crates/cli-index");
    let rows: [(&str, Vec<String>, Option<&str>); 3] = [
        ("(a) watches the root's files", head_watch_lines(dir, root_ok, paths_of_repo_only), None),
        ("(b) root read fails", head_watch_lines(dir, root_err, paths_of_repo_only), Some("not a working copy")),
        ("(c) watch read fails", head_watch_lines(dir, root_ok, paths_err), Some("reftable missing")),
    ];
    for (name, lines, cause) in rows {
        match cause {
            None => assert_eq!(
                lines,
                ["cargo:rerun-if-changed=/repo/.git/HEAD", "cargo:rerun-if-changed=/repo/.git/refs/heads/main"],
                "{name}"
            ),
            Some(cause) => {
                assert_eq!(lines.len(), 1, "{name}: {lines:?}");
                assert!(lines[0].starts_with("cargo:warning=") && lines[0].contains(cause), "{name}: {lines:?}");
            }
        }
    }
}
