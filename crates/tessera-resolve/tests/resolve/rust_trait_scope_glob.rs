//! Trait-call resolution under `use super::*`, outside traits and ambiguous trait impls.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;

const MANIFEST: &str = "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n";

const STORAGE: &[(&str, &str)] = &[
    ("Cargo.toml", MANIFEST),
    ("src/lib.rs", "mod storage;\nmod mem;\nmod repl;\n"),
    ("src/storage.rs", "pub trait Storage { fn row_store(&self) -> u8; }\npub trait StorageTransaction { fn row_store(&self) -> u8; }\n"),
    ("src/mem.rs", "use crate::storage::{Storage, StorageTransaction};\npub struct Mem;\nimpl Storage for Mem {\n fn row_store(&self) -> u8 { 1 }\n}\nimpl StorageTransaction for Mem {\n fn row_store(&self) -> u8 { 2 }\n}\n"),
    ("src/repl.rs", "use crate::storage::Storage;\nmod tests {\n use super::*;\n fn t(s: crate::mem::Mem) {\n  s.row_store();\n }\n}\n"),
];

fn targets(g: &Graph, file: &str, caller: &str, method: &str) -> Vec<String> {
    let mut targets: Vec<_> = g.out_of(|n| n.file_path == file && n.name == caller, &[EdgeKind::Calls])
        .into_iter().filter(|(_, n)| n.name == method)
        .map(|(_, n)| format!("{}@{}", n.file_path, n.start_line)).collect();
    targets.sort();
    targets
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_super_glob_makes_both_storage_traits_ambiguous", || {
        let g = Graph::index(STORAGE);
        assert_eq!(targets(&g, "src/repl.rs", "t", "row_store"), Vec::<String>::new());
    }),
    ("rit_outside_trait_impl_beats_unimported_project_trait", || {
        let g = Graph::index(&[
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", "mod owner;\nmod traits;\nmod caller;\n"),
            ("src/owner.rs", "pub struct S;\nimpl External for S {\n fn m(&self) -> u8 { 1 }\n}\nimpl crate::traits::Project for S {\n fn m(&self) -> u8 { 2 }\n}\n"),
            ("src/traits.rs", "pub trait Project { fn m(&self) -> u8; }\n"),
            ("src/caller.rs", "fn t(s: crate::owner::S) {\n s.m();\n}\n"),
        ]);
        assert_eq!(targets(&g, "src/caller.rs", "t", "m"), ["src/owner.rs@3"]);
    }),
    ("rit_ambiguous_impls_do_not_call_a_trait_default", || {
        let g = Graph::index(&[
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", "mod owner;\nmod traits;\nmod caller;\n"),
            ("src/traits.rs", "pub trait A { fn m(&self) -> u8 { 1 } }\npub trait B { fn m(&self) -> u8; }\n"),
            ("src/owner.rs", "pub struct S;\nimpl crate::traits::A for S {\n fn m(&self) -> u8 { 2 }\n}\nimpl crate::traits::B for S {\n fn m(&self) -> u8 { 3 }\n}\n"),
            ("src/caller.rs", "use crate::traits::{A, B};\nuse crate::owner::S;\nfn t(s: S) {\n s.m();\n}\n"),
        ]);
        assert_eq!(targets(&g, "src/caller.rs", "t", "m"), Vec::<String>::new());
    }),
];

pub(crate) const IGNORED: &[crate::Case] = &[
    // Precise module visibility, unlike the fork's file-based glob approximation at
    // name-matcher.ts:10819 and :11567-11578.
    // Ignored: "fork bug, fix after parity: use-super glob"
    ("rit_super_glob_only_brings_in_the_imported_storage_trait", || {
        let g = Graph::index(STORAGE);
        assert_eq!(targets(&g, "src/repl.rs", "t", "row_store"), ["src/mem.rs@4"]);
    }),
];
