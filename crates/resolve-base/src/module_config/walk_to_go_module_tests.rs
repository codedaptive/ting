// codechi:test zit
use super::{walk_to_go_module, GoModWalkEnd};
use crate::context::MemoryContext;

fn found<'a>(dir: &'a str, module_path: &str) -> GoModWalkEnd<'a> {
    GoModWalkEnd::Found { dir, module_path: module_path.to_string() }
}

#[test]
fn zut_walk_to_go_module_stops_at_nearest_module() {
    // Fork index.ts:791-805: the first go.mod with a module directive on the way up stops the walk.
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/root\n");
    ctx.add_disk_file("svc/go.mod", "module example.com/svc\n");
    let (end, walked) = walk_to_go_module(&ctx, "svc/a/b", |_| false);
    assert_eq!(end, found("svc", "example.com/svc"));
    assert_eq!(walked, vec!["svc/a/b", "svc/a", "svc"]);
}

#[test]
fn zut_walk_to_go_module_skips_go_mod_without_directive() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/root\n");
    ctx.add_disk_file("svc/go.mod", "// module example.com/svc\ngo 1.21\n");
    let (end, walked) = walk_to_go_module(&ctx, "svc", |_| false);
    assert_eq!(end, found("", "example.com/root"));
    assert_eq!(walked, vec!["svc", ""]);
}

#[test]
fn zut_walk_to_go_module_ends_at_root_without_module() {
    let ctx = MemoryContext::default();
    let (end, walked) = walk_to_go_module(&ctx, "a/b", |_| false);
    assert_eq!(end, GoModWalkEnd::Root);
    assert_eq!(walked, vec!["a/b", "a", ""]);
}

#[test]
fn zut_walk_to_go_module_from_root() {
    let ctx = MemoryContext::default();
    assert_eq!(walk_to_go_module(&ctx, "", |_| false), (GoModWalkEnd::Root, vec![""]));
}

#[test]
fn zut_walk_to_go_module_stops_unread_at_known_folder() {
    // The known folder's own go.mod would be found if read; the walk stops before reading it.
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("a/go.mod", "module example.com/a\n");
    let (end, walked) = walk_to_go_module(&ctx, "a/b/c", |dir| dir == "a");
    assert_eq!(end, GoModWalkEnd::Known("a"));
    assert_eq!(walked, vec!["a/b/c", "a/b"]);
}

#[test]
fn zut_walk_to_go_module_known_start_reads_nothing() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/root\n");
    ctx.add_disk_file("x/go.mod", "module example.com/x\n");
    assert_eq!(walk_to_go_module(&ctx, "x", |_| true), (GoModWalkEnd::Known("x"), vec![]));
}
