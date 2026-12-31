// codechi:test rit
use super::cargo_workspace_crate_map::cargo_workspace_crate_map;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use std::sync::Arc;

#[test]
fn a_later_member_overwrites_in_place_and_the_map_is_read_once_per_memo() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[workspace]\nmembers = ['a', 'b', 'c']");
    for (dir, name) in [("a", "my-core"), ("b", "other"), ("c", "my-core")] {
        ctx.add_disk_file(&format!("{dir}/Cargo.toml"), &format!("[package]\nname = '{name}'"));
    }
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let map = cargo_workspace_crate_map(cx);
    assert_eq!(&*map, &[("my_core".into(), "c".into()), ("other".into(), "b".into())]);
    assert!(Arc::ptr_eq(&map, &cargo_workspace_crate_map(cx)));
}

fn manifests(files: &[(&str, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_disk_file(path, text);
    }
    ctx
}

#[test]
fn members_and_globbed_members_map_their_crate_names() {
    let ctx = manifests(&[
        ("Cargo.toml", "[workspace]\nmembers = [\"app\", \"crates/*\"]\n"),
        ("app/Cargo.toml", "[package]\nname = \"app\"\n"),
        ("crates/my-core/Cargo.toml", "[package]\nname = \"my-core\"\n"),
        ("crates/target/Cargo.toml", "[package]\nname = \"built\"\n"),
        ("crates/nameless/Cargo.toml", "[package]\nversion = \"1\"\n"),
    ]);
    let memo = RustMemo::default();
    let map = cargo_workspace_crate_map(RustCx { ctx: &ctx, memo: &memo });
    let pairs: Vec<(&str, &str)> = map.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    assert_eq!(
        pairs,
        [("app", "app"), ("my_core", "crates/my-core")]
    );
}

#[test]
fn no_root_manifest_is_no_workspace() {
    let ctx = manifests(&[("app/Cargo.toml", "[package]\nname = \"app\"\n")]);
    let memo = RustMemo::default();
    assert!(cargo_workspace_crate_map(RustCx { ctx: &ctx, memo: &memo }).is_empty());
}

fn crate_map(ctx: &MemoryContext) -> Vec<(String, String)> {
    let memo = RustMemo::default();
    cargo_workspace_crate_map(RustCx { ctx, memo: &memo }).to_vec()
}

fn pair(name: &str, dir: &str) -> (String, String) {
    (name.to_string(), dir.to_string())
}

/// The fork's `expandGlobMember` (cargo-workspace.ts at 4fdda779) walks from the glob's static prefix and returns before listing once
/// `depth > MAX_GLOB_WALK_DEPTH` (5), so `deep/**` reaches six levels below `deep` and no deeper.
/// The sixth-level crate is mapped; the seventh-level crate is not.
#[test]
fn a_member_seven_levels_below_the_glob_prefix_is_not_a_crate() {
    let ctx = manifests(&[
        ("Cargo.toml", "[workspace]\nmembers = [\"deep/**\"]\n"),
        ("deep/l1/l2/l3/l4/l5/l6/Cargo.toml", "[package]\nname = \"six\"\n"),
        ("deep/l1/l2/l3/l4/l5/l6/l7/Cargo.toml", "[package]\nname = \"seven\"\n"),
    ]);
    assert_eq!(
        crate_map(&ctx),
        [pair("six", "deep/l1/l2/l3/l4/l5/l6")],
        "old: the eight-level npm glob maps `seven` too; new: the fork's five-level walk stops at six levels"
    );
}

/// The fork's `expandGlobMember` (cargo-workspace.ts at 4fdda779) tests only the children its walk visits below the static prefix, so `tools/**`
/// never matches `tools` itself; only the member below `tools` is mapped.
#[test]
fn a_globstar_member_does_not_match_its_own_static_prefix() {
    let ctx = manifests(&[
        ("Cargo.toml", "[workspace]\nmembers = [\"tools/**\"]\n"),
        ("tools/Cargo.toml", "[package]\nname = \"tools-root\"\n"),
        ("tools/a/Cargo.toml", "[package]\nname = \"a\"\n"),
    ]);
    assert_eq!(
        crate_map(&ctx),
        [pair("a", "tools/a")],
        "old: the npm glob maps `tools` (tools_root) too; new: the fork's walk only visits children of `tools`"
    );
}
