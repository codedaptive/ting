// codechi:test rit
//! Sibling unit tests of `rust_path_return`: a path call's value is the return type its function signature writes: a free
//! function in the file, or an associated function of a type (a constructor returns its type). A `?` on a constructor
//! that returns no `Option` or `Result` has no value, and a path the project does not declare has none. An outside type's
//! function names the owner only when it reads as a constructor; methods in different files writing the same other
//! return text have no value.

use super::rust_path_return::rust_path_return;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "use std::fs::File;\npub struct Inner;\npub struct Thing;\nimpl Thing {\n    pub fn new() -> Thing {\n        Thing\n    }\n    pub fn fresh() -> Inner {\n        Inner\n    }\n}\npub fn make() -> Inner {\n    Inner\n}\npub fn lone() -> Option<Inner> {\n    None\n}\nfn f() {\n    let _last = 0;\n}\n";

/// The value of the path call `callee` with `unwraps` `?`s, at the body's `let _last`.
fn value_of(callee: &str, unwraps: usize) -> Option<String> {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let at = SRC.find("let _last").expect("the body is written");
    let r: UnresolvedRef = source_ref(
        SRC,
        "let _last",
        callee,
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    rust_path_return(callee, at, unwraps, &r, cx).map(|w| w.text)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_free_function_returns_its_signature_type() {
    assert_eq!(value_of("make", 0).as_deref(), Some("Inner"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_associated_function_returns_its_signature_type() {
    assert_eq!(value_of("Thing::fresh", 0).as_deref(), Some("Inner"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_constructor_returns_its_type() {
    assert_eq!(value_of("Thing::new", 0).as_deref(), Some("Thing"));
}

/// Enhanced control (constructor unwrap): `Thing::new` returns `Thing`, not an `Option` or `Result`, so a `?` on it has no
/// value.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_try_on_a_constructor_that_returns_no_option_has_no_value() {
    assert_eq!(value_of("Thing::new", 1), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_try_on_a_free_function_returning_an_option_gives_its_payload() {
    assert_eq!(value_of("lone", 1).as_deref(), Some("Inner"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_path_the_project_does_not_declare_has_no_value() {
    assert_eq!(value_of("nothing", 0), None);
}

fn unit_path_return(callee: &str) -> Option<String> {
    let ctx = ::resolve_base::context::MemoryContext::default();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let r = source_ref("here", "here", "here", "f", "src/lib.rs", ReferenceKind::Edge(EdgeKind::Calls));
    rust_path_return(callee, 0, 0, &r, cx).map(|w| w.text)
}

#[test]
fn zut_outside_nonconstructing_function_has_no_value() {
    assert_eq!(unit_path_return("Arc::clone"), None);
}

#[test]
fn zut_outside_new_returns_owner() {
    assert_eq!(unit_path_return("Arc::new").as_deref(), Some("Arc"));
}

#[test]
fn zut_outside_with_capacity_returns_owner() {
    assert_eq!(unit_path_return("Vec::with_capacity").as_deref(), Some("Vec"));
}

mod integration {
    use super::*;

    // Fork name-matcher.ts:12570-12597 (4fdda779): outside owners only survive constructors;
    // non-self return text from methods in different files is ambiguous.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_assoc_outside_nonconstructing_function_has_no_value() {
        assert_eq!(value_of("Arc::clone", 0), None);
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_assoc_outside_constructor_names_return_the_owner() {
        for (callee, expected) in [
            ("Arc::new", "Arc"),
            ("File::open", "File"),
            ("Vec::with_capacity", "Vec"),
            ("HashMap::new", "HashMap"),
            ("Arc::default", "Arc"),
            ("Arc::from", "Arc"),
            ("Arc::create", "Arc"),
            ("Arc::connect", "Arc"),
            ("Arc::bind", "Arc"),
            ("Arc::empty", "Arc"),
            ("Arc::new_cyclic", "Arc"),
            ("Arc::from_raw", "Arc"),
        ] {
            assert_eq!(value_of(callee, 0).as_deref(), Some(expected), "{callee}");
        }
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_assoc_outside_nonconstructor_prefix_is_not_a_constructor() {
        assert_eq!(value_of("Arc::newly", 0), None);
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_assoc_methods_in_different_files_have_no_shared_return_location() {
        let site = "pub struct Thing;\nfn caller() { let _last = 0; }\n";
        let ctx = rust_project(&[
            ("src/lib.rs", site),
            ("src/one.rs", "impl Thing { fn make() -> Other { Other } }"),
            ("src/two.rs", "impl Thing { fn make() -> Other { Other } }"),
        ]);
        let memo = RustMemo::default();
        let cx = RustCx { ctx: &ctx, memo: &memo };
        let at = site.find("let _last").unwrap();
        let r = source_ref(site, "let _last", "Thing::make", "from", "src/lib.rs", ReferenceKind::Edge(EdgeKind::Calls));
        assert_eq!(rust_path_return("Thing::make", at, 0, &r, cx).map(|w| w.text), None);
    }

    /// Correct Rust typing, deliberately contrary to fork name-matcher.ts:12576-12580 (4fdda779).
    #[test]
    #[ignore = "fork bug, fix after parity: outside Arc::clone typing"]
    fn zit_assoc_arc_clone_should_return_arc_after_parity() {
        assert_eq!(value_of("Arc::clone", 0).as_deref(), Some("Arc"));
    }
}
