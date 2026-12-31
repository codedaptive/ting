// codechi:test rit
use super::rust_local_use_path::rust_local_use_path;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use crate::test_support::RustCaller;

const CALLER: &str = concat!(
    "use std::fs;\n",
    "use crate::b;\n",
    "fn alias() {\n",
    "    use crate::b as a;\n",
    "    a::take();\n",
    "}\n",
    "fn split() {\n",
    "    use crate::b as a;\n",
    "    {\n",
    "        mod a {}\n",
    "        a::take();\n",
    "    }\n",
    "}\n",
    "fn rest() {\n",
    "    fs::read();\n",
    "    b::take();\n",
    "    other::take();\n",
    "}\n",
);

fn fixture() -> RustCaller {
    RustCaller {
        ctx: rust_project(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "pub mod b; mod caller;\n"),
            ("src/b.rs", "pub fn take() {}\n"),
            ("src/caller.rs", CALLER),
        ]),
    }
}

/// `path` as read at its `nth` (0-based) occurrence in src/caller.rs, in the file's own module.
fn read(path: &str, nth: usize, expand: bool) -> Option<String> {
    let p = fixture();
    let memo = RustMemo::default();
    let offset = CALLER.match_indices(path).nth(nth).map(|(i, _)| i).expect("the fixture writes the path");
    let segs = path.split("::").map(String::from).collect();
    rust_local_use_path(segs, "src/caller.rs", offset, None, expand, RustCx { ctx: &p.ctx, memo: &memo })
        .map(|s| s.join("::"))
}

// name-matcher.ts:11203-11214: a head a function's `use … as` binds is that use's path.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_block_uses_alias_is_expanded() {
    assert_eq!(read("a::take", 0, true).as_deref(), Some("crate::b::take"));
}

// name-matcher.ts:11201: with no expansion asked for, the path stays as written.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn without_expansion_the_path_stays() {
    assert_eq!(read("a::take", 0, false).as_deref(), Some("a::take"));
}

// name-matcher.ts:11199-11204,11221: a nearer block `mod` of the head's name refuses.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_nearer_block_mod_refuses() {
    assert_eq!(read("a::take", 1, true), None);
}

// name-matcher.ts:11191: a head the standard library alone binds refuses.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_std_head_refuses() {
    assert_eq!(read("fs::read", 0, true), None);
}

// name-matcher.ts:11203: a module's own `use`, or none, leaves the path for the module walk.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_module_use_or_none_leaves_the_path() {
    assert_eq!(read("b::take", 0, true).as_deref(), Some("b::take"));
    assert_eq!(read("other::take", 0, true).as_deref(), Some("other::take"));
}
