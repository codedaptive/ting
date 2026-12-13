//! Fork rust-crate-path-calls.test.ts, free-function cases: crate-root/reexport/module paths, package/lib names,
//! dependency bounds, bin targets, std module negatives, and the own-crate control. Type/trait methods, local type
//! identity, reference impls, leading-:: type calls and the fork's order-kit known limit are path-call guards in
//! `rust_receivers_crate_path_calls.rs`.

use crate::support::e2e::Graph;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_free_function_paths_walk_only_the_callers_crate_and_its_manifest_dependencies", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[workspace]\nmembers = [\"pk\", \"mrk\", \"lk\", \"other\"]\n"),
            ("pk/Cargo.toml", "[package]\nname = \"persistence-kit\"\n[lib]\nname = \"persistence_kit\"\npath = \"src/lib.rs\"\n"),
            ("pk/src/lib.rs", "mod in_list;\npub mod store;\npub use in_list::{query_in_chunks, delete_in_chunks};\n"),
            ("pk/src/in_list.rs", "pub fn query_in_chunks(n: usize) -> usize { n }\npub fn delete_in_chunks(n: usize) -> usize { n }\n"),
            ("pk/src/store.rs", "pub fn open_store() {}\n"),
            ("mrk/Cargo.toml", "[package]\nname = \"model-runtime-kit\"\n"),
            ("mrk/src/lib.rs", "pub mod process_policy;\npub mod worker_command;\n"),
            ("mrk/src/process_policy.rs", "pub fn is_coreml_contention(s: &str) {}\n"),
            ("mrk/src/worker_command.rs", "pub fn run_from_args() {}\n"),
            ("lk/Cargo.toml", "[package]\nname = \"locus-kit\"\n[dependencies]\npersistence-kit = { path = \"../pk\" }\nmodel-runtime-kit = { path = \"../mrk\" }\n[dev-dependencies]\npersistence-kit = { path = \"../pk\", features = [\"test-support\"] }\n"),
            ("lk/src/lib.rs", "pub mod callers; pub mod own; pub mod fs;\n"),
            ("lk/src/own.rs", "pub fn enumerate() {}\n"),
            ("lk/src/fs.rs", "pub fn read() {}\n"),
            ("lk/src/callers.rs", "use std::fs;\npub fn via_reexport_query() { persistence_kit::query_in_chunks(1); }\npub fn via_reexport_delete() { persistence_kit::delete_in_chunks(1); }\npub fn via_crate_module() { persistence_kit::store::open_store(); }\npub fn via_crate_module_policy() { model_runtime_kit::process_policy::is_coreml_contention(\"x\"); }\npub fn control_crate_fn() { crate::own::enumerate(); }\npub fn loads() { fs::read(\"x\"); }\npub fn unrelated() { other_kit::query_in_chunks(1); }\n"),
            ("lk/src/bin/worker.rs", "fn main() { model_runtime_kit::worker_command::run_from_args(); }\n"),
            ("other/Cargo.toml", "[package]\nname = \"other-kit\"\n"),
            ("other/src/lib.rs", "pub mod store;\npub fn query_in_chunks(n: usize) -> usize { n }\npub fn delete_in_chunks(n: usize) -> usize { n }\n"),
            ("other/src/store.rs", "pub fn open_store() {}\n"),
        ]);
        let callers = "lk/src/callers.rs";
        assert_eq!(
            g.calls_of(callers, "via_reexport_query"),
            ["function query_in_chunks pk/src/in_list.rs:1"]
        );
        assert_eq!(
            g.calls_of(callers, "via_reexport_delete"),
            ["function delete_in_chunks pk/src/in_list.rs:2"]
        );
        assert_eq!(
            g.calls_of(callers, "via_crate_module"),
            ["function open_store pk/src/store.rs:1"]
        );
        assert_eq!(
            g.calls_of(callers, "via_crate_module_policy"),
            ["function is_coreml_contention mrk/src/process_policy.rs:1"]
        );
        assert_eq!(
            g.calls_of("lk/src/bin/worker.rs", "main"),
            ["function run_from_args mrk/src/worker_command.rs:1"]
        );
        assert_eq!(
            g.calls_of(callers, "control_crate_fn"),
            ["function enumerate lk/src/own.rs:1"]
        );
        assert!(g.calls_of(callers, "loads").is_empty());
        assert!(g.calls_of(callers, "unrelated").is_empty());
    }),
];
