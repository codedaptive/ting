// codechi:test rit
use super::rust_placed_by_name::rust_placed_by_name;
use ::resolve_base::context::MemoryContext;
use crate::rust::{RustCx, RustMemo};

fn placed(files: &[(&str, &str)], file: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    for (path, text) in files { ctx.add_file(path, text); }
    let memo = RustMemo::default();
    rust_placed_by_name(file, RustCx { ctx: &ctx, memo: &memo })
}

// fork 4fdda779 name-matcher.ts:10219-10223
#[test]
fn zut_target_root_and_binary_entrypoints_are_placed() {
    assert!(placed(&[("src/lib.rs", "")], "src/lib.rs"));
    assert!(placed(&[("src/lib.rs", ""), ("src/custom.rs", "fn main() {}")], "src/custom.rs"));
    assert!(placed(&[("src/lib.rs", ""), ("src/custom.rs", "#![no_main]")], "src/custom.rs"));
    assert!(!placed(&[("mod.rs", "")], "mod.rs"));
}

// fork 4fdda779 name-matcher.ts:10224-10240
#[test]
fn zut_plain_declarations_place_child_files_in_both_owner_forms() {
    assert!(placed(&[("src/lib.rs", "mod a;"), ("src/a.rs", "")], "src/a.rs"));
    assert!(placed(&[("src/lib.rs", "mod a;"), ("src/a.rs", "mod b;"), ("src/a/b.rs", "")], "src/a/b.rs"));
    assert!(placed(&[("src/lib.rs", "mod a;"), ("src/a/mod.rs", "mod b;"), ("src/a/b.rs", "")], "src/a/b.rs"));
}

// fork 4fdda779 name-matcher.ts:10224-10253
#[test]
fn zut_inline_parent_modules_place_their_child() {
    assert!(placed(&[("src/main.rs", "mod components { pub mod home; }"), ("src/components/home.rs", "")], "src/components/home.rs"));
}

// fork 4fdda779 name-matcher.ts:10228-10240
#[test]
fn zut_a_top_level_mod_does_not_place_a_file_under_an_inline_modules_directory() {
    assert!(!placed(&[("src/lib.rs", "mod home;"), ("src/components/home.rs", "")], "src/components/home.rs"));
}

// fork 4fdda779 name-matcher.ts:10219-10240,9853-9855
#[test]
fn zut_undeclared_and_path_only_files_are_not_placed_by_name() {
    assert!(!placed(&[("src/lib.rs", ""), ("src/x/other.rs", "")], "src/x/other.rs"));
    assert!(!placed(&[("src/lib.rs", "#[path = \"a.rs\"] mod a;"), ("src/a.rs", "")], "src/a.rs"));
}
