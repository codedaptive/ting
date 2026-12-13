use resolve_scope_data::RustMemo;
use resolve_rust_context::RustCx;
use resolve_rust_modules::rust_walk_modules;
use resolve_rust_roots::{Walked, rust_file_module};

fn segs(path: &str) -> Vec<String> {
    path.split("::").map(String::from).collect()
}

#[test]
fn path_module_walks_down_and_back_to_crate_root() {
    let mut ctx = ::resolve_base_model::context::MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "#[path = \"x/other.rs\"] mod foo;\npub fn top() {}\n");
    ctx.add_file("src/x/other.rs", "pub fn bar() {}\nfn call() { super::top(); crate::top(); }\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let root = resolve_rust_roots::rust_crate_root_module("src/lib.rs", cx).expect("root");
    let file = |walk: Option<Walked>| match walk { Some(Walked::Module(m)) => Some(m.file), _ => None };
    assert_eq!(file(rust_walk_modules(&segs("foo"), &root, cx, 0)), Some("src/x/other.rs".into()));
    let other = rust_file_module("src/x/other.rs", cx);
    assert_eq!(file(rust_walk_modules(&segs("super"), &other, cx, 0)), Some("src/lib.rs".into()));
    assert_eq!(file(rust_walk_modules(&segs("crate"), &other, cx, 0)), Some("src/lib.rs".into()));
}
