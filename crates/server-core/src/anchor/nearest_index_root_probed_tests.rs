// codechi:test zut
use super::admit::Admit;
use super::nearest_index_root_probed::nearest_index_root_probed;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

#[test]
fn nearest_index_root_probed_walks_up_to_the_first_index_or_stop() {
    for (row, path, index, stop, expected, asked) in [
        ("Index stops the walk", "/p/a/b/c", Some("/p/a"), None, Ok(Some("/p/a")), vec!["/p/a/b/c", "/p/a/b", "/p/a"]),
        ("the start dir itself", "/p/a", Some("/p/a"), None, Ok(Some("/p/a")), vec!["/p/a"]),
        ("lexical dots", "/p/a/./x/../b", Some("/p/a"), None, Ok(Some("/p/a")), vec!["/p/a/b", "/p/a"]),
        ("Skip everywhere", "/p/a", None, None, Ok(None), vec!["/p/a", "/p", "/"]),
        ("Stop returns its dir, nothing above asked", "/p/a/b", Some("/p"), Some("/p/a"), Err("/p/a"), vec!["/p/a/b", "/p/a"]),
        ("Index below a Stop wins", "/p/a/b", Some("/p/a/b"), Some("/p/a"), Ok(Some("/p/a/b")), vec!["/p/a/b"]),
    ] {
        let seen = RefCell::new(Vec::new());
        let admits = |dir: &Path| {
            seen.borrow_mut().push(dir.to_path_buf());
            if stop.is_some_and(|stop| dir == Path::new(stop)) {
                Admit::Stop
            } else if index.is_some_and(|index| dir == Path::new(index)) {
                Admit::Index
            } else {
                Admit::Skip
            }
        };
        let expected = expected.map(|found| found.map(PathBuf::from)).map_err(PathBuf::from);
        assert_eq!(nearest_index_root_probed(Path::new(path), &admits), expected, "{row}");
        assert_eq!(seen.into_inner(), asked.into_iter().map(PathBuf::from).collect::<Vec<_>>(), "{row}");
    }
}
