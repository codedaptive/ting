//! Four Rust `#[path]` claim cases, as integration tests.
//! Real source-files detection and extract output feed resolve's public ReferenceResolver through the shared
//! e2e::Graph fixture; no nodes, calls or claims are fabricated. Case 3 leaves bare private_scale unasserted.

use crate::support::e2e::Graph;
use ::shared_model::{Edge, EdgeKind, Node, ReferenceKind};

const MANIFEST: &str =
    "[package]\nname = \"path-claim\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

fn calls_at<'a>(g: &'a Graph, file: &str, line: u32) -> Vec<(&'a Edge, &'a Node)> {
    g.out_of(|node| node.file_path == file, &[EdgeKind::Calls])
        .into_iter()
        .filter(|(edge, _)| edge.line == Some(line))
        .collect()
}

fn assert_call(g: &Graph, file: &str, line: u32, target_file: &str, target_name: &str) {
    let found = calls_at(g, file, line);
    let targets: Vec<_> = found
        .iter()
        .map(|(_, target)| (target.file_path.as_str(), target.name.as_str()))
        .collect();
    assert_eq!(
        targets,
        [(target_file, target_name)],
        "{file}:{line}; edges {:?}; failed {:?}",
        g.edges(),
        g.failed()
    );
}

pub(crate) const CASES: &[crate::Case] = &[
    // Case 1: the declaration's module name and the loaded file's super/crate paths agree across extract and resolve.
    ("rit_rust_path_claim_binds_module_calls_and_super_and_crate_from_the_loaded_file", || {
        let g = Graph::index(&[
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", "#[path = \"x/other.rs\"] mod foo;\npub fn top() {}\npub fn run() {\n    foo::bar();\n    foo::Thing::make();\n}\n"),
            ("src/x/other.rs", "pub fn bar() {\n    super::top();\n    crate::top();\n}\npub struct Thing;\nimpl Thing {\n    pub fn make() -> Self { Thing }\n}\n"),
            // Conventional-location namesakes must not replace the explicit path or its declaring parent.
            ("src/foo.rs", "pub fn bar() {}\npub struct Thing;\nimpl Thing { pub fn make() -> Self { Thing } }\n"),
            ("src/x.rs", "pub fn top() {}\n"),
        ]);
        assert_call(&g, "src/lib.rs", 4, "src/x/other.rs", "bar");
        assert_call(&g, "src/lib.rs", 5, "src/x/other.rs", "make");
        let make = calls_at(&g, "src/lib.rs", 5);
        assert_eq!(make[0].1.qualified_name, "Thing::make");
        assert_call(&g, "src/x/other.rs", 2, "src/lib.rs", "top");
        assert_call(&g, "src/x/other.rs", 3, "src/lib.rs", "top");
    }),
    // Case 2: src/ location must not make the helper's crate::local name the library's namesake.
    ("rit_rust_path_claim_makes_a_source_helper_part_of_the_declaring_test_target", || {
        let g = Graph::index(&[
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", "pub fn local() {}\n"),
            ("tests/t.rs", "#[path = \"../src/helper_impl.rs\"] mod helper;\npub fn local() {}\n#[test]\nfn check() { helper::run(); }\n"),
            ("src/helper_impl.rs", "pub fn run() {\n    crate::local();\n}\n"),
        ]);
        assert_call(&g, "tests/t.rs", 4, "src/helper_impl.rs", "run");
        assert_call(&g, "src/helper_impl.rs", 2, "tests/t.rs", "local");
    }),
    // Case 3: only super::scale is asserted; neither presence nor absence of bare private_scale is pinned.
    ("rit_rust_path_claim_lets_an_external_unit_test_reach_its_declaring_modules_super", || {
        let g = Graph::index(&[
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", "pub mod scaling;\n"),
            ("src/scaling.rs", "pub fn scale() {}\nfn private_scale() {}\n#[cfg(test)]\n#[path = \"../tests/unit/scaling_tests.rs\"] mod tests;\n"),
            ("tests/unit/scaling_tests.rs", "use super::*;\n#[test]\nfn check() {\n    super::scale();\n    private_scale();\n}\n"),
            ("tests/unit.rs", "pub fn scale() {}\n"),
        ]);
        assert_call(
            &g,
            "tests/unit/scaling_tests.rs",
            4,
            "src/scaling.rs",
            "scale",
        );
    }),
    // Case 4: two loaders cannot assign their shared helper a single test crate. One loader is the positive control.
    ("rit_rust_path_claim_does_not_assign_a_shared_helper_to_either_of_two_test_targets", || {
        let files = [
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", "pub fn local() {}\n"),
            ("tests/a.rs", "#[path = \"common/helper.rs\"] mod helper;\npub fn local() {}\n#[test]\nfn check() { helper::run(); }\n"),
            ("tests/b.rs", "#[path = \"common/helper.rs\"] mod helper;\npub fn local() {}\n#[test]\nfn check() { helper::run(); }\n"),
            ("tests/common/helper.rs", "pub fn run() {\n    crate::local();\n    same_file();\n}\nfn same_file() {}\n"),
        ];
        let single_files: Vec<_> = files
            .iter()
            .copied()
            .filter(|(file, _)| *file != "tests/b.rs")
            .collect();
        let single = Graph::index(&single_files);
        assert_call(&single, "tests/common/helper.rs", 2, "tests/a.rs", "local");

        let shared = Graph::index(&files);
        assert!(
            calls_at(&shared, "tests/common/helper.rs", 2).is_empty(),
            "{:?}",
            shared.edges()
        );
        let failed: Vec<_> = shared
            .failed()
            .iter()
            .filter(|reference| {
                reference.file_path == "tests/common/helper.rs"
                    && reference.line == 2
                    && reference.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
            })
            .collect();
        assert_eq!(
            failed.len(),
            1,
            "the extractor supplied the unresolved crate::local call: {:?}",
            shared.failed()
        );
        assert_eq!(failed[0].reference_name, "crate::local");
        assert_call(
            &shared,
            "tests/common/helper.rs",
            3,
            "tests/common/helper.rs",
            "same_file",
        );
    }),
];
