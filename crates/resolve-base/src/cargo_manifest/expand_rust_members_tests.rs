// codechi:test zit
use super::expand_rust_members::expand_rust_members;
use crate::context::MemoryContext;

#[test]
fn literal_members_clean_slashes_and_deduplicate_without_globbing() {
    let ctx = MemoryContext::default();
    let members = ["crates\\alpha/", "crates/alpha", "missing"].map(String::from);
    assert_eq!(
        expand_rust_members(&members, &ctx),
        ["crates/alpha", "missing"]
    );
}

#[test]
fn root_glob_walks_depth_first_but_never_hidden_or_skipped_children() {
    let mut ctx = MemoryContext::default();
    for path in [
        "a/sub/Cargo.toml",
        "b/Cargo.toml",
        "a/target/no/Cargo.toml",
        ".hidden/Cargo.toml",
    ] {
        ctx.add_disk_file(path, "");
    }
    assert_eq!(
        expand_rust_members(&["**".into()], &ctx),
        ["a", "a/sub", "b"]
    );
}

#[test]
fn negated_member_glob_walks_to_full_depth() {
    let mut ctx = MemoryContext::default();
    for path in ["a/b/c/d/e/Cargo.toml", "crates/x/Cargo.toml"] {
        ctx.add_disk_file(path, "");
    }
    assert_eq!(
        expand_rust_members(&["!crates/*".into()], &ctx),
        ["a", "a/b", "a/b/c", "a/b/c/d", "a/b/c/d/e", "crates"]
    );
}

#[test]
fn bracket_range_covering_slash_walks_to_full_depth() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("a/b/c/Cargo.toml", "");
    assert_eq!(expand_rust_members(&["a[.-0]b/*".into()], &ctx), ["a/b/c"]);
}

#[test]
fn cargo_glob_member_expansion_keeps_regex_forms_and_skips_oversized_fork_crashes() {
    let mut ctx = MemoryContext::default();
    for path in ["crates/10/Cargo.toml", "crates/alpha/Cargo.toml"] {
        ctx.add_disk_file(path, "");
    }
    // Oracle: crates/{10..12}* emits crates/[10-12]... and matches crates/10, not crates/alpha.
    assert_eq!(
        expand_rust_members(&["crates/{10..12}*".into()], &ctx),
        ["crates/10"]
    );
    assert!(expand_rust_members(&[format!("{}*", "a".repeat(65536))], &ctx).is_empty());
}

/// The fork's `expandMembers` (cargo-workspace.ts:232-233 at 4fdda779) skips a member whose normalized path escapes
/// the root (`escapesRoot`, src/utils.ts:136: `..`, `../…` or absolute) before reading or listing it.
/// Of these literals, only `app` is retained.
#[test]
fn a_literal_member_outside_the_root_is_skipped() {
    let ctx = MemoryContext::default();
    let members = ["../shared", "/abs/crate", "a/../../b", "app"].map(String::from);
    assert_eq!(
        expand_rust_members(&members, &ctx),
        ["app"],
        "old: `../shared`, `/abs/crate` and `a/../../b` are kept; new: a member escaping the root is skipped"
    );
}

/// The fork's `expandMembers` (cargo-workspace.ts:232-233 at 4fdda779) skips `../*` before `expandGlobMember` lists
/// anything, so this escaping glob expands to nothing.
#[test]
fn a_glob_member_outside_the_root_expands_to_nothing() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("../shared/Cargo.toml", "[package]\nname = \"shared\"\n");
    assert_eq!(
        expand_rust_members(&["../*".into()], &ctx),
        Vec::<String>::new(),
        "old: `../*` lists `..` and yields `../shared`; new: a glob escaping the root is skipped unlisted"
    );
}
