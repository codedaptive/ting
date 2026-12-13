//! Fork rust-foreign-impl-calls.test.ts (f2b04c92): a crate can't declare a method on `String`, `Vec`, `Arc` or `NonNull`,
//! only implement a trait for one, so a call reaches such an impl only as Rust picks it: a std trait the crate implements
//! for one of its own types (`impl From<Idi> for String`) only when the argument is that type; a crate trait
//! (`impl Storage for Vec<Slot>`) only where it is in scope. The fork's `callsOf(file, name)` is the calls out of a file
//! whose target is named `name`, as `file@line`, sorted and once each: `calls_named_in` below. All three fork cases
//! (127-139) are ported. Fixture as in the fork's `beforeAll` (the fork's `tests/files.rs` is written under `tests/`).

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;

include!("../fixtures/rust/foreign_impl_calls.rs");

/// `file@line` of each `calls` target named `name` out of the nodes of `file`, sorted and once each (the fork's
/// `callsOf`).
fn calls_named_in(g: &Graph, file: &str, name: &str) -> Vec<String> {
    let mut out: Vec<String> = g
        .out_of(|n| n.file_path == file, &[EdgeKind::Calls])
        .into_iter()
        .filter(|(_, t)| t.name == name)
        .map(|(_, t)| format!("{}@{}", t.file_path, t.start_line))
        .collect();
    out.sort();
    out.dedup();
    out
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_call_into_a_project_impl_on_a_std_type_is_no_std_trait_impl_unless_the_argument_is_its_type", || {
        // fork :127-129: `String::from("dx")` and `OsString::from("--release")` in cli.rs take a `&str`, not an `Idi` or `Str`.
        let g = Graph::index(FILES);
        assert_eq!(
            calls_named_in(&g, "src/cli.rs", "from"),
            Vec::<String>::new()
        );
    }),
    ("rit_a_call_into_a_project_impl_on_a_std_type_reaches_it_when_the_argument_is_that_type", || {
        // fork :131-134: `String::from(Idi::Install)` (windows.rs:6) and `OsString::from(name)` with `name: Str` (names.rs:6).
        let g = Graph::index(FILES);
        assert_eq!(
            calls_named_in(&g, "src/windows.rs", "from"),
            ["src/windows.rs@6"]
        );
        assert_eq!(
            calls_named_in(&g, "src/names.rs", "from"),
            ["src/names.rs@6"]
        );
    }),
    ("rit_a_call_reaches_a_project_traits_impl_only_where_the_trait_is_in_scope", || {
        // fork :136-139: `slots.iter()` with `Storage` imported (store.rs:8), and `files.iter()` in tests/files.rs with no
        // `Storage` in scope (nothing: a Vec's own `iter`).
        let g = Graph::index(FILES);
        assert_eq!(
            calls_named_in(&g, "src/slots.rs", "iter"),
            ["src/store.rs@8"]
        );
        assert_eq!(
            calls_named_in(&g, "tests/files.rs", "iter"),
            Vec::<String>::new()
        );
    }),
];
