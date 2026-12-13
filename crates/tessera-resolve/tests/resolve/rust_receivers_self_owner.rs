//! Fork rust-self-owner.test.ts (#1861, f2b04c92): `self.reset()` in a method of `Target` links to `Target`'s `reset` only
//! when the owner is proven: a same-named type in another module never lends a method the owner lacks, a local owner
//! keeps its own `reset` despite a same-named type elsewhere, a unique owner whose impl is split across files
//! resolves, and indistinguishable inline-module owners are declined.
//!
//! Ported: the four cold `targets(...)` checks. Not ported: the second test's three `cg.sync()` rewrites (fork
//! 42-47, the file edited back and forth under a sync): sync's, the same as fork rust-receiver-chains 253.
//! The fork's `targets(file)` reads the `run` method of `Target` in `file`; here the method named `run` in that file
//! (each fixture has one).

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;

/// `file:qualifiedName` of each `calls` target out of the method `run` of `file`, sorted.
fn run_targets(g: &Graph, file: &str) -> Vec<String> {
    let mut out: Vec<String> = g
        .out_of(
            |n| n.file_path == file && n.kind == NodeKind::Method && n.name == "run",
            &[EdgeKind::Calls],
        )
        .into_iter()
        .map(|(_, t)| format!("{}:{}", t.file_path, t.qualified_name))
        .collect();
    out.sort();
    out
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_does_not_borrow_a_missing_method_from_a_same_named_type_in_another_module", || {
        // fork :26-33 (#1861): `caller.rs`'s `Target` has no `reset`; `decoy.rs`'s `Target` has one, and is not it.
        let g = Graph::index(&[
            (
                "Cargo.toml",
                "[package]\nname=\"owners\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
            ),
            ("src/lib.rs", "pub mod caller; pub mod decoy;"),
            (
                "src/caller.rs",
                "pub struct Target;\nimpl Target { pub fn run(&self) { self.reset(); } }",
            ),
            (
                "src/decoy.rs",
                "pub struct Target;\nimpl Target { pub fn reset(&self) {} }",
            ),
        ]);
        assert_eq!(run_targets(&g, "src/caller.rs"), Vec::<String>::new());
    }),
    ("rit_keeps_a_proven_local_owner_despite_a_same_named_type_and_method_in_another_module", || {
        // fork :35-41, cold half (#1861): `caller.rs`'s own `reset` is the one `self.reset()` links to.
        // The fork's sync rewrites (42-47) are sync's.
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname=\"owners\"\nversion=\"0.1.0\"\nedition=\"2021\"\n"),
            ("src/lib.rs", "pub mod caller; pub mod decoy;"),
            (
                "src/caller.rs",
                "pub struct Target;\nimpl Target { pub fn reset(&self) {} }\nimpl Target { pub fn run(&self) { self.reset(); } }",
            ),
            ("src/decoy.rs", "pub struct Target;\nimpl Target { pub fn reset(&self) {} }"),
        ]);
        assert_eq!(
            run_targets(&g, "src/caller.rs"),
            ["src/caller.rs:Target::reset"]
        );
    }),
    ("rit_keeps_a_unique_owner_whose_impl_is_split_across_files", || {
        // fork :50-56 (#1861): `Target` is declared in lib.rs; caller.rs's impl of it links to lib.rs's `reset`.
        let g = Graph::index(&[
            (
                "Cargo.toml",
                "[package]\nname=\"owners\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
            ),
            (
                "src/lib.rs",
                "pub mod caller;\npub struct Target;\nimpl Target { pub fn reset(&self) {} }",
            ),
            (
                "src/caller.rs",
                "use crate::Target;\nimpl Target { pub fn run(&self) { self.reset(); } }",
            ),
        ]);
        assert_eq!(
            run_targets(&g, "src/caller.rs"),
            ["src/lib.rs:Target::reset"]
        );
    }),
    ("rit_declines_indistinguishable_inline_module_owners_instead_of_claiming_one", || {
        // fork :58-68 (#1861): `mod a`'s `Target` has `reset`; `mod b`'s `Target` has `run`, which must not claim `a`'s.
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname=\"owners\"\nversion=\"0.1.0\"\nedition=\"2021\"\n"),
            (
                "src/lib.rs",
                "mod a {\n    pub struct Target;\n    impl Target { pub fn reset(&self) {} }\n  }\n  mod b {\n    pub struct Target;\n    impl Target { pub fn run(&self) { self.reset(); } }\n  }",
            ),
        ]);
        assert_eq!(run_targets(&g, "src/lib.rs"), Vec::<String>::new());
    }),
];
