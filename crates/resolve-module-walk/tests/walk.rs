use resolve_module_walk::{walk_to_go_module, GoModWalkEnd};
use std::collections::HashMap;

fn found<'a>(dir: &'a str, module_path: &str) -> GoModWalkEnd<'a> {
    GoModWalkEnd::Found { dir, module_path: module_path.to_string() }
}

#[test]
fn zut_walk_to_go_module_stops_at_nearest_module() {
    // Fork index.ts:791-805: the first go.mod with a module directive on the way up stops the walk.
    let mut files = HashMap::new();
    files.insert("go.mod", "module example.com/root\n");
    files.insert("svc/go.mod", "module example.com/svc\n");
    let (end, walked) = walk_to_go_module(|p| files.get(p).map(|s| s.to_string()), "svc/a/b", |_| false);
    assert_eq!(end, found("svc", "example.com/svc"));
    assert_eq!(walked, vec!["svc/a/b", "svc/a", "svc"]);
}

#[test]
fn zut_walk_to_go_module_skips_go_mod_without_directive() {
    let mut files = HashMap::new();
    files.insert("go.mod", "module example.com/root\n");
    files.insert("svc/go.mod", "// module example.com/svc\ngo 1.21\n");
    let (end, walked) = walk_to_go_module(|p| files.get(p).map(|s| s.to_string()), "svc", |_| false);
    assert_eq!(end, found("", "example.com/root"));
    assert_eq!(walked, vec!["svc", ""]);
}

#[test]
fn zut_walk_to_go_module_ends_at_root_without_module() {
    let (end, walked) = walk_to_go_module(|_| None, "a/b", |_| false);
    assert_eq!(end, GoModWalkEnd::Root);
    assert_eq!(walked, vec!["a/b", "a", ""]);
}

#[test]
fn zut_walk_to_go_module_stops_unread_at_known_folder() {
    // The known folder's own go.mod would be found if read; the walk stops before reading it.
    let mut files = HashMap::new();
    files.insert("a/go.mod", "module example.com/a\n");
    let (end, walked) = walk_to_go_module(|p| files.get(p).map(|s| s.to_string()), "a/b/c", |dir| dir == "a");
    assert_eq!(end, GoModWalkEnd::Known("a"));
    assert_eq!(walked, vec!["a/b/c", "a/b"]);
}

#[test]
fn zut_walk_to_go_module_known_start_reads_nothing() {
    assert_eq!(walk_to_go_module(|_| panic!("known folder read"), "x", |_| true), (GoModWalkEnd::Known("x"), vec![]));
}

#[test]
fn module_directive_needs_a_nonempty_path() {
    use resolve_module_walk::go_mod_module_path;
    for text in ["", "// module ignored", "module", "module \"\"", "module bad path"] {
        assert_eq!(go_mod_module_path(text), None);
    }
    for text in ["module a", "module 'a' // suffix", "go 1.23\nmodule \"a\""] {
        assert_eq!(go_mod_module_path(text).as_deref(), Some("a"));
    }
}
