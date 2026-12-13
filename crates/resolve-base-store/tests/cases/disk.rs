use graph_memory::MemoryGraph;
use resolve_test_project::TempProject;
use resolve_base_model::context::ResolutionContext;
use resolve_base_store::{MemoBounds, StoreContext};
use std::sync::Arc;

#[test]
fn existence_is_rooted_lexically_but_config_reads_can_leave_the_project() {
    let t = TempProject::new("root", |_| MemoryGraph::default());
    t.write("../outside/config", "base");
    t.write("src/lib.rs", "fn f() {}");
    let ctx = StoreContext::new(&t.store, t.root());
    for path in ["", "src", "src/../src/lib.rs", "../root/src", "src//./lib.rs"] {
        assert!(ctx.file_exists(path), "{path}");
    }
    for path in ["missing", "../outside", "src/../../outside/config", ".."] {
        assert!(!ctx.file_exists(path), "{path}");
    }
    assert_eq!(ctx.read_file("../outside/config").as_deref(), Some("base"));
    assert!(ctx.file_exists(t.root().join("src").to_str().unwrap()));
    assert!(!ctx.file_exists(t.root().join("../outside").to_str().unwrap()));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("../outside", t.root().join("link")).unwrap();
        assert!(ctx.file_exists("link/config"));
    }
}

#[test]
fn directories_are_sorted_and_invalid_utf8_file_contents_are_unreadable() {
    let t = TempProject::new("listing", |_| MemoryGraph::default());
    t.write("z/a", "");
    t.write("a/b", "");
    std::fs::write(t.root().join("file"), [0xff]).unwrap();
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(ctx.list_directories(""), ["a", "z"]);
    assert!(ctx.read_file("file").is_none());
}

#[test]
fn line_reads_are_shared_until_memoization_is_disabled() {
    let t = TempProject::new("lines", |_| MemoryGraph::default());
    t.write("f", "a\r\nb\n");
    let cached = StoreContext::new(&t.store, t.root());
    let live = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
    let lines = cached.read_lines("f").unwrap();
    assert_eq!(&*lines, ["a", "b", ""]);
    assert_eq!(live.read_lines("f"), Some(lines.clone()));
    t.write("f", "changed");
    assert!(Arc::ptr_eq(&lines, &cached.read_lines("f").unwrap()));
    assert_eq!(&*live.read_lines("f").unwrap(), ["changed"]);
}

#[test]
fn forgetting_supertypes_refreshes_only_the_named_nodes_and_always_advances_generation() {
    let t = TempProject::new("supertypes", |_| MemoryGraph::default());
    let ctx = StoreContext::new(&t.store, t.root());
    let read = || {
        for id in ["a", "b"] {
            assert!(ctx.get_supertype_nodes(id).is_empty());
            assert!(ctx.get_unresolved_supertype_names(id).is_empty());
        }
    };
    let initial = ctx.supertype_generation();
    read();
    ctx.forget_supertypes([]);
    assert_eq!(ctx.supertype_generation(), initial + 1);
    read();
    ctx.forget_supertypes(["b"]);
    assert_eq!(ctx.supertype_generation(), initial + 2);
    read();
    for method in ["edges_out", "references_from"] {
        assert_eq!(ctx.profile().reads[method].calls, 3, "{method}");
    }
}
