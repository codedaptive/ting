// codechi:test zut
use std::path::Path;

#[test]
fn preparing_graph_file_path() {
    for (state, id, expected) in [
        ("state", 1, "state/graphs/preparing/1.db"),
        ("a/b", 42, "a/b/graphs/preparing/42.db"),
    ] {
        assert_eq!(super::preparing_graph_file_path(Path::new(state), id), Path::new(expected));
    }
}
