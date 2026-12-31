// codechi:test rit
//! Fork rust-crate-path-calls.test.ts (f2b04c92), the type and trait path cases `rust_crate_path_calls.rs` leaves out:
//! cases 4, 5, 9-19 of the fork's `it` list (`rust_crate_path_calls.rs` holds 1, 2, 3, 6, 7, 8 and 20). The whole fork
//! fixture is kept, with every workspace crate, so each namesake (the crate a caller does not depend on, the inline
//! `mod a`s, the fn-local `Cache`) is present as in the fork. Paths are the fork's own. The fork's `callsFrom` reads
//! `kind name file`, which is `calls_from` here. Cases 10 and 14 follow the fork's file at the pin 4fdda779, where
//! their answers differ from f2b04c92's.
//!
//! Known limit (case 16, the fork's `it.fails`): the fork's actual answer is pinned as an active test
//! (`b::Cache::open`, line 19), and the correct answer (`a::Cache::open`, line 10) sits beside it as an ignored test
//! (source citation in that test's reason). Nothing else is ignored.

use crate::support::e2e::Graph;
use ::shared::EdgeKind;

const MRK: &str = "packages/kits/ModelRuntimeKit/rust";
const LK: &str = "packages/kits/LocusKit/rust";
const OK_DIR: &str = "packages/kits/OtherKit/rust";
const IK_LIB: &str = "packages/kits/InlineKit/rust/src/lib.rs";
const FLK_LIB: &str = "packages/kits/FnLocalKit/rust/src/lib.rs";
const UAK_LIB: &str = "packages/kits/UseAliasKit/rust/src/lib.rs";
const SNK: &str = "packages/kits/StdNamesakeKit/rust";
const ORK_LIB: &str = "packages/kits/OrderKit/rust/src/lib.rs";
const RIK_LIB: &str = "packages/kits/RefImplKit/rust/src/lib.rs";
const ERK_LIB: &str = "packages/kits/ExternRootKit/rust/src/lib.rs";
const CALLERS: &str = "packages/kits/LocusKit/rust/src/callers.rs";

const FILES: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        r#"[workspace]
resolver = "2"
members = [
    "packages/kits/PersistenceKit/rust",
    "packages/kits/ModelRuntimeKit/rust",
    "packages/kits/LocusKit/rust",
    "packages/kits/OtherKit/rust",
    "packages/kits/InlineKit/rust",
    "packages/kits/FnLocalKit/rust",
    "packages/kits/UseAliasKit/rust",
    "packages/kits/StdNamesakeKit/rust",
    "packages/kits/OrderKit/rust",
    "packages/kits/RefImplKit/rust",
    "packages/kits/ExternA/rust",
    "packages/kits/ExternRootKit/rust",
]
"#,
    ),
    (
        "packages/kits/PersistenceKit/rust/Cargo.toml",
        "[package]\nname = \"persistence-kit\"\nversion = \"0.1.0\"\n\n[lib]\nname = \"persistence_kit\"\npath = \"src/lib.rs\"\n",
    ),
    (
        "packages/kits/PersistenceKit/rust/src/lib.rs",
        "mod in_list;\npub mod store;\npub use in_list::{query_in_chunks, delete_in_chunks};\n",
    ),
    (
        "packages/kits/PersistenceKit/rust/src/in_list.rs",
        "pub fn query_in_chunks(n: usize) -> usize {\n    n\n}\n\npub fn delete_in_chunks(n: usize) -> usize {\n    n\n}\n",
    ),
    (
        "packages/kits/PersistenceKit/rust/src/store.rs",
        "pub fn open_store() -> usize {\n    0\n}\n",
    ),
    (
        "packages/kits/ModelRuntimeKit/rust/Cargo.toml",
        "[package]\nname = \"model-runtime-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/ModelRuntimeKit/rust/src/lib.rs",
        "pub mod process_policy;\nmod installed_package;\npub use installed_package::*;\npub mod worker_command;\n",
    ),
    (
        "packages/kits/ModelRuntimeKit/rust/src/process_policy.rs",
        "pub fn is_coreml_contention(s: &str) -> bool {\n    s.is_empty()\n}\n",
    ),
    (
        "packages/kits/ModelRuntimeKit/rust/src/installed_package.rs",
        "pub struct InstalledModelPackage {\n    pub id: usize,\n}\n\nimpl InstalledModelPackage {\n    pub fn read(id: usize) -> InstalledModelPackage {\n        InstalledModelPackage { id }\n    }\n}\n",
    ),
    (
        "packages/kits/ModelRuntimeKit/rust/src/worker_command.rs",
        "pub fn run_from_args() {}\n",
    ),
    (
        "packages/kits/LocusKit/rust/Cargo.toml",
        "[package]\nname = \"locus-kit\"\nversion = \"0.1.0\"\n\n[dependencies]\npersistence-kit = { path = \"../../PersistenceKit/rust\" }\nmodel-runtime-kit = { path = \"../../ModelRuntimeKit/rust\" }\n\n[dev-dependencies]\npersistence-kit = { path = \"../../PersistenceKit/rust\", features = [\"test-support\"] }\n",
    ),
    (
        "packages/kits/LocusKit/rust/src/lib.rs",
        "pub mod fact_enumeration;\nmod fact_canonical_deletion;\npub mod callers;\npub mod uses_std;\npub mod m;\npub mod shapes;\n",
    ),
    (
        "packages/kits/LocusKit/rust/src/fact_enumeration.rs",
        "pub struct FactCanonicalValueStore;\n\npub fn enumerate() -> usize {\n    0\n}\n",
    ),
    // The impl lives in a different file than the struct.
    (
        "packages/kits/LocusKit/rust/src/fact_canonical_deletion.rs",
        "impl crate::fact_enumeration::FactCanonicalValueStore {\n    pub(crate) fn delete_for_source(n: usize) -> usize {\n        n\n    }\n}\n",
    ),
    // A trait, and a struct of the same name in another module with an inherent method of the trait's method's name.
    (
        "packages/kits/LocusKit/rust/src/m.rs",
        "pub trait SomeTrait {\n    fn get() -> usize;\n}\n",
    ),
    (
        "packages/kits/LocusKit/rust/src/shapes.rs",
        "pub struct SomeTrait;\n\nimpl SomeTrait {\n    pub fn get() -> usize {\n        0\n    }\n}\n",
    ),
    (
        "packages/kits/LocusKit/rust/src/callers.rs",
        r#"pub fn via_reexport_query() -> usize {
    persistence_kit::query_in_chunks(1)
}

pub fn via_reexport_delete() -> usize {
    persistence_kit::delete_in_chunks(1)
}

pub fn via_crate_module() -> usize {
    persistence_kit::store::open_store()
}

pub fn via_crate_module_policy() -> bool {
    model_runtime_kit::process_policy::is_coreml_contention("x")
}

pub fn via_crate_type_method() -> usize {
    model_runtime_kit::InstalledModelPackage::read(1).id
}

pub fn via_crate_impl_elsewhere() -> usize {
    crate::fact_enumeration::FactCanonicalValueStore::delete_for_source(2)
}

pub fn control_crate_fn() -> usize {
    crate::fact_enumeration::enumerate()
}

pub fn via_trait_path() -> usize {
    crate::m::SomeTrait::get()
}

pub fn via_missing_module() -> usize {
    crate::nowhere::InstalledModelPackage::read(1).id
}

pub fn via_std_traits() -> String {
    let _n: usize = Default::default();
    String::from("x")
}
"#,
    ),
    (
        "packages/kits/LocusKit/rust/src/uses_std.rs",
        "use std::fs;\n\npub fn loads() {\n    let _ = fs::read(\"x\");\n}\n",
    ),
    (
        "packages/kits/LocusKit/rust/src/bin/worker.rs",
        "fn main() {\n    model_runtime_kit::worker_command::run_from_args();\n}\n",
    ),
    // A workspace crate LocusKit does not depend on, with namesakes.
    (
        "packages/kits/OtherKit/rust/Cargo.toml",
        "[package]\nname = \"other-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/OtherKit/rust/src/lib.rs",
        r#"pub mod store;

pub fn query_in_chunks(n: usize) -> usize {
    n
}

pub fn delete_in_chunks(n: usize) -> usize {
    n
}

pub struct InstalledModelPackage {
    pub id: usize,
}

impl InstalledModelPackage {
    pub fn read(id: usize) -> InstalledModelPackage {
        InstalledModelPackage { id }
    }
}
"#,
    ),
    (
        "packages/kits/OtherKit/rust/src/store.rs",
        "pub fn open_store() -> usize {\n    1\n}\n",
    ),
    // Two inline modules in one file, each with a `Cache`: a's has only a trait's provided `open`, b's an inherent `open`.
    (
        "packages/kits/InlineKit/rust/Cargo.toml",
        "[package]\nname = \"inline-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/InlineKit/rust/src/lib.rs",
        r#"pub mod a {
    pub struct Cache;
    pub trait Open {
        fn open() -> usize {
            1
        }
    }
    impl Open for Cache {}
}

pub mod b {
    pub struct Cache;
    impl Cache {
        pub fn open() -> usize {
            2
        }
    }
}

use a::Open;

pub fn caller() -> usize {
    crate::a::Cache::open()
}

pub fn control_b() -> usize {
    crate::b::Cache::open()
}
"#,
    ),
    // The crate root's `Cache` has only a trait's provided `open`; a function declares a `Cache` of its own, whose inherent
    // `open` is no root `Cache`'s.
    (
        "packages/kits/FnLocalKit/rust/Cargo.toml",
        "[package]\nname = \"fn-local-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/FnLocalKit/rust/src/lib.rs",
        r#"pub struct Cache;
pub trait Open {
    fn open() -> usize {
        1
    }
}
impl Open for Cache {}

pub fn build_local() {
    struct Cache;
    impl Cache {
        pub fn open() -> usize {
            2
        }
    }
    let _ = Cache::open();
}

pub fn caller() -> usize {
    crate::Cache::open()
}
"#,
    ),
    // Two modules with a `Cache` each; a `use` in caller's body makes `a` name crate::b there, as a `mod a` in caller_mod's
    // body makes `a` that module there, so neither's `a::Cache::open()` is module a's.
    (
        "packages/kits/UseAliasKit/rust/Cargo.toml",
        "[package]\nname = \"use-alias-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/UseAliasKit/rust/src/lib.rs",
        r#"pub mod a {
    pub struct Cache;
    impl Cache {
        pub fn open() -> usize {
            1
        }
    }
}

pub mod b {
    pub struct Cache;
    impl Cache {
        pub fn open() -> usize {
            2
        }
    }
}

pub fn caller() -> usize {
    use crate::b as a;
    a::Cache::open()
}

pub fn control_a() -> usize {
    a::Cache::open()
}

pub fn caller_mod() -> usize {
    mod a {
        pub use crate::b::Cache;
    }
    a::Cache::open()
}
"#,
    ),
    // A crate whose own `core::cell` module declares a `RefCell::new`: in user.rs, which declares no `core`,
    // `core::cell::RefCell` is std's.
    (
        "packages/kits/StdNamesakeKit/rust/Cargo.toml",
        "[package]\nname = \"std-namesake-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/StdNamesakeKit/rust/src/lib.rs",
        "pub mod core;\npub mod user;\n",
    ),
    (
        "packages/kits/StdNamesakeKit/rust/src/user.rs",
        "pub fn caller() {\n    let _a = core::cell::RefCell::new(1);\n    let _b = std::cell::RefCell::new(2);\n}\n\npub fn control() -> usize {\n    crate::core::cell::RefCell::new(3).0\n}\n",
    ),
    ("packages/kits/StdNamesakeKit/rust/src/core/mod.rs", "pub mod cell;\n"),
    (
        "packages/kits/StdNamesakeKit/rust/src/core/cell.rs",
        "pub struct RefCell(pub usize);\n\nimpl RefCell {\n    pub fn new(n: usize) -> RefCell {\n        RefCell(n)\n    }\n}\n",
    ),
    // A function declared before the crate's own `pub mod a` declares a `mod a` of its own; at module level `a` is still
    // the crate's module a. (Fork fixture lines 381-384.)
    (
        "packages/kits/OrderKit/rust/Cargo.toml",
        "[package]\nname = \"order-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/OrderKit/rust/src/lib.rs",
        r#"pub fn decoy() {
    mod a {
        pub use crate::b::Cache;
    }
}

pub mod a {
    pub struct Cache;
    impl Cache {
        pub fn open() -> usize {
            1
        }
    }
}

pub mod b {
    pub struct Cache;
    impl Cache {
        pub fn open() -> usize {
            2
        }
    }
}

pub fn via_order() -> usize {
    a::Cache::open()
}
"#,
    ),
    // `Cache` takes the trait's provided `open`; the `impl` for `&Cache` writes its own, which is the reference type's,
    // never `Cache`'s.
    (
        "packages/kits/RefImplKit/rust/Cargo.toml",
        "[package]\nname = \"ref-impl-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/RefImplKit/rust/src/lib.rs",
        r#"pub struct Cache;

pub trait Open {
    fn open() -> usize {
        1
    }
}

impl Open for Cache {}

impl Open for &crate::Cache {
    fn open() -> usize {
        3
    }
}

pub fn caller() -> usize {
    crate::Cache::open()
}
"#,
    ),
    // The external crate `a`, and a crate that depends on it and declares a `mod a` of its own: `::a::Cache::open()` names
    // the external crate's (edition 2021).
    (
        "packages/kits/ExternA/rust/Cargo.toml",
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    ),
    (
        "packages/kits/ExternA/rust/src/lib.rs",
        "pub struct Cache;\n\nimpl Cache {\n    pub fn open() -> usize {\n        2\n    }\n}\n",
    ),
    (
        "packages/kits/ExternRootKit/rust/Cargo.toml",
        "[package]\nname = \"extern-root-kit\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\na = { path = \"../../ExternA/rust\" }\n",
    ),
    (
        "packages/kits/ExternRootKit/rust/src/lib.rs",
        r#"pub mod a {
    pub struct Cache;
    impl Cache {
        pub fn open() -> usize {
            1
        }
    }
}

pub fn caller() -> usize {
    ::a::Cache::open()
}
"#,
    ),
];

/// `kind name file` of each `calls` target out of the nodes of `file` named `name`, sorted and once each (the fork's
/// `callsFrom`).
fn calls_from(g: &Graph, file: &str, name: &str) -> Vec<String> {
    let mut out: Vec<String> = g
        .out_of(
            |n| n.file_path == file && n.name == name,
            &[EdgeKind::Calls],
        )
        .into_iter()
        .map(|(_, t)| format!("{} {} {}", t.kind.as_str(), t.name, t.file_path))
        .collect();
    out.sort();
    out.dedup();
    out
}

#[test]
fn rit_a_path_to_a_type_s_method_behind_a_glob_reexported_private_module_reaches_it() {
    // fork :510-513 (case 4): `model_runtime_kit::InstalledModelPackage::read(1)`; also case 7's type-method row (:525-528):
    // no target lies in OtherKit, the workspace crate LocusKit does not depend on.
    let g = Graph::index(FILES);
    assert_eq!(
        calls_from(&g, CALLERS, "via_crate_type_method"),
        [format!("method read {MRK}/src/installed_package.rs")]
    );
    let in_other: Vec<String> = calls_from(&g, CALLERS, "via_crate_type_method")
        .into_iter()
        .filter(|t| t.contains(OK_DIR))
        .collect();
    assert_eq!(in_other, Vec::<String>::new());
}

#[test]
fn rit_a_crate_module_path_to_a_type_whose_impl_lives_in_another_file_reaches_that_impl() {
    // fork :515-518 (case 5): `crate::fact_enumeration::FactCanonicalValueStore::delete_for_source(2)`, impl in
    // fact_canonical_deletion.rs.
    let g = Graph::index(FILES);
    assert_eq!(
        calls_from(&g, CALLERS, "via_crate_impl_elsewhere"),
        [format!(
            "method delete_for_source {LK}/src/fact_canonical_deletion.rs"
        )]
    );
}

#[test]
fn rit_std_s_default_default_and_string_from_link_nothing_in_the_project() {
    // fork :535-537 (case 9): `Default::default()` and `String::from("x")` in callers.rs.
    let g = Graph::index(FILES);
    assert_eq!(
        calls_from(&g, CALLERS, "via_std_traits"),
        Vec::<String>::new()
    );
}

#[test]
fn rit_a_path_to_a_trait_s_function_reaches_the_trait_s_own_declaration_never_a_namesake_struct_s_method() {
    // fork :539-542 at 4fdda779 (case 10): `crate::m::SomeTrait::get()` reaches the trait's own declared `get` in m.rs,
    // never the inherent `get` of `shapes.rs`'s namesake struct `SomeTrait`.
    let g = Graph::index(FILES);
    assert_eq!(
        calls_from(&g, CALLERS, "via_trait_path"),
        [format!("method get {LK}/src/m.rs")]
    );
}

#[test]
fn rit_a_path_through_a_module_that_does_not_exist_stays_unlinked() {
    // fork :543-545 (case 11): `crate::nowhere::InstalledModelPackage::read(1)`.
    let g = Graph::index(FILES);
    assert_eq!(
        calls_from(&g, CALLERS, "via_missing_module"),
        Vec::<String>::new()
    );
}

#[test]
fn rit_a_path_to_a_type_in_one_inline_module_never_reaches_a_namesake_method_in_another() {
    // fork :547-564 (case 12): `crate::a::Cache::open()` (line 23) reaches nothing or a's trait's provided `open` (line 4),
    // never `b`'s `open` (line 14); `crate::b::Cache::open()` (control, line 27) reaches b's.
    let g = Graph::index(FILES);
    let targets = g.calls_at(IK_LIB, "caller");
    assert!(!targets.contains(&format!("{IK_LIB}@14")), "{targets:?}");
    assert!(
        targets.iter().all(|t| t == &format!("{IK_LIB}@4")),
        "{targets:?}"
    );
    assert_eq!(g.calls_at(IK_LIB, "control_b"), [format!("{IK_LIB}@14")]);
}

#[test]
fn rit_a_path_never_reaches_the_method_of_a_namesake_type_a_function_declares_in_its_own_body() {
    // fork :566-581 (case 13): `crate::Cache::open()` (line 20) reaches nothing or the trait's provided `open` (line 3),
    // never `build_local`'s own `Cache::open` (line 12).
    let g = Graph::index(FILES);
    let targets = g.calls_at(FLK_LIB, "caller");
    assert!(!targets.contains(&format!("{FLK_LIB}@12")), "{targets:?}");
    assert!(
        targets.iter().all(|t| t == &format!("{FLK_LIB}@3")),
        "{targets:?}"
    );
}

#[test]
fn rit_a_use_in_the_body_shadows_module_a_so_its_a_path_never_reaches_module_a_s_method() {
    // fork :584-604 at 4fdda779 (case 14): `use crate::b as a; a::Cache::open()` in `caller` reaches module b's `open`
    // (line 13), never module a's (its `a` is crate::b); `control_a` (no `use`) reaches module a's `open` (line 4).
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at(UAK_LIB, "caller"), [format!("{UAK_LIB}@13")]);
    assert_eq!(g.calls_at(UAK_LIB, "control_a"), [format!("{UAK_LIB}@4")]);
}

#[test]
fn rit_a_mod_in_the_body_shadows_module_a_so_its_a_path_never_reaches_module_a_s_method() {
    // fork :606-626 (case 15): `mod a { pub use crate::b::Cache; }` in `caller_mod`'s body makes `a::Cache::open()` b's
    // `open` (line 13) or nothing, never module a's (line 4); `control_a` still reaches module a's.
    let g = Graph::index(FILES);
    let targets = g.calls_at(UAK_LIB, "caller_mod");
    assert!(!targets.contains(&format!("{UAK_LIB}@4")), "{targets:?}");
    assert!(
        targets.iter().all(|t| t == &format!("{UAK_LIB}@13")),
        "{targets:?}"
    );
    assert_eq!(g.calls_at(UAK_LIB, "control_a"), [format!("{UAK_LIB}@4")]);
}

#[test]
fn rit_known_limit_fork_actual_a_path_in_order_kit_reaches_b_s_open_not_a_s() {
    // fork :628-642 (case 16, `it.fails`). The fork's actual answer, pinned active: `via_order`'s `a::Cache::open()`
    // reaches b's `open` (line 19). Source: name-matcher.ts rustModBlocks (8758-8773) sets a block's `parent` to the
    // innermost enclosing `mod` block, so the function-local `mod a` in `decoy` has the root's (null) parent, as the
    // root's `pub mod a` does; rustSubmodule (8965-8970) takes the first block named `a` with that parent in source
    // order, which is decoy's; its `pub use crate::b::Cache` gives b's Cache, whose impl identity (11533-11552) selects
    // b's `open`.
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at(ORK_LIB, "via_order"), [format!("{ORK_LIB}@19")]);
}

#[test]
#[ignore = "Correct answer beside the fork's actual (known limit, fork it.fails at crate-path-calls.test.ts:628-642): \
            the root's `pub mod a` Cache::open at line 10 is what `a::Cache::open()` names; the fork's name-matcher.ts:8969 \
            walk takes the function-local `mod a` first. Unignore when the same-parent module walk is fixed."]
fn rit_known_limit_correct_a_path_in_order_kit_reaches_a_s_open() {
    // fork :628-642, the correct answer the fork's `it.fails` asserts (a::Cache::open at line 10).
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at(ORK_LIB, "via_order"), [format!("{ORK_LIB}@10")]);
}

#[test]
fn rit_an_impl_for_a_reference_to_the_type_is_never_the_types_method() {
    // fork :644-662 (case 17): `crate::Cache::open()` links nothing: `Cache` takes the trait's provided `open` (line 4), and
    // the `impl Open for &Cache` (line 12) is the reference type's, never a target.
    let g = Graph::index(FILES);
    let targets = g.calls_at(RIK_LIB, "caller");
    assert!(!targets.contains(&format!("{RIK_LIB}@12")), "{targets:?}");
    assert_eq!(targets, Vec::<String>::new());
}

#[test]
fn rit_a_leading_colon_path_names_the_external_crate_and_never_the_local_mod_a() {
    // fork :664-683 (case 18): `::a::Cache::open()` in edition 2021 names the external crate `a` (ExternA, line 4); the
    // local `mod a`'s `open` (ERK lib.rs line 4) is not reached, and no edge is made.
    let g = Graph::index(FILES);
    let targets = g.calls_at(ERK_LIB, "caller");
    assert!(!targets.contains(&format!("{ERK_LIB}@4")), "{targets:?}");
    assert_eq!(targets, Vec::<String>::new());
}

#[test]
fn rit_a_std_path_to_a_type_links_nothing_and_the_projects_own_path_still_reaches_its_method() {
    // fork :685-690 (case 19): `core::cell::RefCell::new` and `std::cell::RefCell::new` in user.rs link nothing (a crate
    // declares `core`, but user.rs does not); the project's `crate::core::cell::RefCell::new` (control) reaches its own
    // `new` in core/cell.rs.
    let g = Graph::index(FILES);
    assert_eq!(
        calls_from(&g, &format!("{SNK}/src/user.rs"), "caller"),
        Vec::<String>::new()
    );
    assert_eq!(
        calls_from(&g, &format!("{SNK}/src/user.rs"), "control"),
        [format!("method new {SNK}/src/core/cell.rs")]
    );
}
