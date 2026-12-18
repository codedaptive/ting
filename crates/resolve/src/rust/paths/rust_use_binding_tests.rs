// codechi:test rit
//! Sibling unit tests of `RustUseBinding`, read through `rust_use_bindings`: the path ends with
//! the item's own name, and `block` is `None` at file level and the innermost block's braces
//! inside one.

use super::rust_use_binding::RustUseBinding;
use super::rust_use_bindings::rust_use_bindings;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;

// `g`'s body opens at byte 19 (line 2 starts at 8) and closes at byte 43 (line 4 starts at 39),
// inside `mod m`'s braces at 6 and 45.
const SRC: &str = "mod m {\n    fn g() {\n        use z::w;\n    }\n}\n\
                   use ::s::t;\nuse k::{l::{o}, self as kk};\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_binding_ends_with_the_items_name_and_holds_its_innermost_block() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let bindings = rust_use_bindings("src/lib.rs", cx).expect("the file is read");
    let rows: [(&str, &[&str], Option<(usize, usize)>); 4] = [
        ("w", &["z", "w"], Some((19, 43))),
        ("t", &["s", "t"], None),
        ("o", &["k", "l", "o"], None),
        ("kk", &["k"], None),
    ];
    for (name, path, block) in rows {
        let want = RustUseBinding {
            path: path.iter().map(|part| part.to_string()).collect(),
            block,
        };
        assert_eq!(bindings.get(name).cloned(), Some(vec![want]), "name {name}");
    }
}
