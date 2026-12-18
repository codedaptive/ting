// codechi:test rit
//! Sibling unit tests of `rust_use_bindings`: each name a file's `use`s bind, with its paths in written order and the
//! block each `use` sits in, read once per memo.

use std::sync::Arc;

use super::rust_use_binding::RustUseBinding;
use super::rust_use_bindings::rust_use_bindings;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;

const SRC: &str =
    "use a::b::{c, d as e, self, *};\nuse x::y as _;\nfn f() {\n    use p::q::c;\n}\n";

fn path(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|p| p.to_string()).collect()
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn each_bound_name_maps_to_its_paths_in_written_order_and_is_read_once() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    // `f`'s body: its `{` at byte 54 (line 3 starts at 47) and its `}` at byte 73 (line 5).
    let body = Some((54, 73));
    let bindings = rust_use_bindings("src/lib.rs", cx).expect("the file is read");
    let rows: [(&str, Option<Vec<RustUseBinding>>); 6] = [
        (
            "c",
            Some(vec![
                RustUseBinding {
                    path: path(&["a", "b", "c"]),
                    block: None,
                },
                RustUseBinding {
                    path: path(&["p", "q", "c"]),
                    block: body,
                },
            ]),
        ),
        (
            "e",
            Some(vec![RustUseBinding {
                path: path(&["a", "b", "d"]),
                block: None,
            }]),
        ),
        (
            "b",
            Some(vec![RustUseBinding {
                path: path(&["a", "b"]),
                block: None,
            }]),
        ),
        ("d", None),
        ("y", None),
        ("_", None),
    ];
    for (name, want) in rows {
        assert_eq!(bindings.get(name).cloned(), want, "name {name}");
    }
    assert_eq!(bindings.len(), 3, "only c, e and b are bound");
    let again = rust_use_bindings("src/lib.rs", cx).expect("the file is read");
    assert!(
        Arc::ptr_eq(&bindings, &again),
        "the second call is the memo's"
    );
}
