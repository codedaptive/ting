// codechi:test rit
//! Sibling unit tests of `is_rust_foreign_impl_callable`: a project's own methods and non-methods are always callable. A
//! method of a std type is callable only when no std inherent method of that name shadows it, and a std type's trait impl
//! is callable where its trait is in scope, or, when the impl names a project type as its trait argument, where that
//! argument's first call argument is that type.

use super::is_rust_foreign_impl_callable::is_rust_foreign_impl_callable;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::ReferenceKind;

const CALL: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

fn method_at(ctx: &MemoryContext, file: &str, name: &str, line: u32) -> Node {
    ctx.get_nodes_in_file(file)
        .into_iter()
        .find(|n| n.name == name && n.start_line == line)
        .unwrap_or_else(|| panic!("no {name} at {line}"))
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_project_owners_method_is_callable() {
    let lib = "pub struct Thing;\nimpl Thing {\n    pub fn get(&self) -> u8 {\n        1\n    }\n}\nfn f(t: Thing) {\n    let _last = t.get();\n}\n";
    let ctx = rust_project(&[("src/lib.rs", lib)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let get = declared(&ctx, "src/lib.rs", "get");
    let from = declared(&ctx, "src/lib.rs", "f");
    let r: UnresolvedRef = source_ref(lib, "t.get()", "get", &from.id, "src/lib.rs", CALL);
    assert!(is_rust_foreign_impl_callable(&get, &r, cx));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_non_method_is_callable() {
    let lib = "pub struct Thing;\nfn f() {\n    let _last = 0;\n}\n";
    let ctx = rust_project(&[("src/lib.rs", lib)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let thing = declared(&ctx, "src/lib.rs", "Thing");
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(lib, "let _last", "Thing", &from.id, "src/lib.rs", CALL);
    assert!(is_rust_foreign_impl_callable(&thing, &r, cx));
}

/// Enhanced control (std inherent shadow): `NonNull::as_ref` is std's inherent method, so a project trait's `as_ref` on
/// `NonNull<Thing>` is never the call (the fork's `rustStdMethods` answers before the trait impl).
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_std_inherent_method_name_shadows_a_project_trait_impl_on_that_std_type() {
    let lib = "use std::ptr::NonNull;\npub trait Shape {\n    fn as_ref(&self) -> u8;\n}\npub struct Thing;\nimpl Shape for NonNull<Thing> {\n    fn as_ref(&self) -> u8 {\n        1\n    }\n}\nfn f(p: NonNull<Thing>) {\n    let _last = p.as_ref();\n}\n";
    let ctx = rust_project(&[("src/lib.rs", lib)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let impl_as_ref = method_at(&ctx, "src/lib.rs", "as_ref", 7);
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(lib, "p.as_ref()", "as_ref", &from.id, "src/lib.rs", CALL);
    assert!(!is_rust_foreign_impl_callable(&impl_as_ref, &r, cx));
}

/// A std type's trait impl is callable where its trait is in scope: in the impl's own file (fork `isRustTraitInScope`
/// answers true for the target's file), and not from a file that neither declares nor imports the trait.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_std_types_trait_impl_is_callable_only_where_its_trait_is_in_scope() {
    let lib = "pub mod traits;\npub mod caller;\nimpl traits::Describe for String {\n    fn describe(&self) -> u8 {\n        1\n    }\n}\nfn f(s: String) {\n    let _last = s.describe();\n}\n";
    let traits = "pub trait Describe {\n    fn describe(&self) -> u8;\n}\n";
    let caller = "pub fn g(s: String) {\n    let _last = s.describe();\n}\n";
    let ctx = rust_project(&[
        ("src/lib.rs", lib),
        ("src/traits.rs", traits),
        ("src/caller.rs", caller),
    ]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let describe = method_at(&ctx, "src/lib.rs", "describe", 4);
    let from = declared(&ctx, "src/lib.rs", "f");
    let same_file = source_ref(
        lib,
        "s.describe()",
        "describe",
        &from.id,
        "src/lib.rs",
        CALL,
    );
    let other_file = source_ref(
        caller,
        "s.describe()",
        "describe",
        &from.id,
        "src/caller.rs",
        CALL,
    );
    assert!(is_rust_foreign_impl_callable(&describe, &same_file, cx));
    assert!(!is_rust_foreign_impl_callable(&describe, &other_file, cx));
}

/// A std type's trait impl with a project type as its trait argument (`impl From<Thing> for String`) is callable where the
/// call's first argument is that project type, and not where it is another type.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_std_types_trait_impl_over_a_project_argument_follows_the_first_argument() {
    let lib = "pub struct Thing;\npub struct Other;\nimpl From<Thing> for String {\n    fn from(x: Thing) -> String {\n        String::new()\n    }\n}\nfn f(t: Thing) {\n    let _last = String::from(t);\n}\nfn g(o: Other) {\n    let _last = String::from(o);\n}\n";
    let ctx = rust_project(&[("src/lib.rs", lib)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from_impl = method_at(&ctx, "src/lib.rs", "from", 4);
    let f = declared(&ctx, "src/lib.rs", "f");
    let g = declared(&ctx, "src/lib.rs", "g");
    let with_thing = source_ref(
        lib,
        "String::from(t)",
        "String::from",
        &f.id,
        "src/lib.rs",
        CALL,
    );
    let with_other = source_ref(
        lib,
        "String::from(o)",
        "String::from",
        &g.id,
        "src/lib.rs",
        CALL,
    );
    assert!(is_rust_foreign_impl_callable(&from_impl, &with_thing, cx));
    assert!(!is_rust_foreign_impl_callable(&from_impl, &with_other, cx));
}
