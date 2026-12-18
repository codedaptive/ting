// codechi:test rit
use super::rust_file_module::rust_file_module;
use super::rust_walk_modules::rust_walk_modules;
use super::walked::Walked;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;

mod integration {
    use super::*;

    // fork 4fdda779 name-matcher.ts:10309-10317,10331-10341,10404-10420,10443-10456
    #[test]
    fn zit_path_module_walks_down_and_back_to_crate_root() {
        let mut ctx = ::resolve_base::context::MemoryContext::default();
        ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
        ctx.add_file("src/lib.rs", "#[path = \"x/other.rs\"] mod foo;\npub fn top() {}\n");
        ctx.add_file("src/x/other.rs", "pub fn bar() {}\nfn call() { super::top(); crate::top(); }\n");
        let memo = RustMemo::default();
        let cx = RustCx { ctx: &ctx, memo: &memo };
        let root = super::super::rust_crate_root_module::rust_crate_root_module("src/lib.rs", cx).expect("root");
        let file = |walk: Option<Walked>| match walk { Some(Walked::Module(m)) => Some(m.file), _ => None };
        assert_eq!(file(rust_walk_modules(&segs("foo"), &root, cx, 0)), Some("src/x/other.rs".into()));
        let other = rust_file_module("src/x/other.rs", cx);
        assert_eq!(file(rust_walk_modules(&segs("super"), &other, cx, 0)), Some("src/lib.rs".into()));
        assert_eq!(file(rust_walk_modules(&segs("crate"), &other, cx, 0)), Some("src/lib.rs".into()));
    }
}

fn segs(path: &str) -> Vec<String> {
    path.split("::").map(String::from).collect()
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn crate_super_and_self_paths_walk_the_projects_modules() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let caller = rust_file_module("src/caller.rs", cx);
    let file = |p: &str| match rust_walk_modules(&segs(p), &caller, cx, 0) {
        Some(Walked::Module(m)) => Some(m.file),
        _ => None,
    };
    assert_eq!(file("crate::util").as_deref(), Some("src/util.rs"));
    assert_eq!(file("super::models").as_deref(), Some("src/models.rs"));
    assert_eq!(file("app::util").as_deref(), Some("src/util.rs"));
    assert_eq!(file("self").as_deref(), Some("src/caller.rs"));
    assert_eq!(file("crate::nothing"), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn std_and_dependency_paths_are_outside() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let caller = rust_file_module("src/caller.rs", cx);
    assert_eq!(rust_walk_modules(&segs("std::fs"), &caller, cx, 0), Some(Walked::Outside));
    assert_eq!(rust_walk_modules(&segs("external::x"), &caller, cx, 0), Some(Walked::Outside));
    assert_eq!(rust_walk_modules(&segs("unknown"), &caller, cx, 0), None);
}
