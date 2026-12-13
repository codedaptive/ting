//! The root a Rust path's `crate::` names, as the manifest says: a `[[bin]]` or `[lib]` with a `path` of its own
//! (ripgrep's `crates/core/main.rs`), and a package whose `name` its manifest writes after an array (fork
//! `rust-crate-roots.test.ts`).

use ::shared_model::EdgeKind;

use crate::support::e2e::Graph;
use crate::support::rust_e2e::kind_qn_at;

/// The fork's `describeEdges`: `kind qn file:line` of each `kind` edge out of the nodes of `file` (named `name`).
fn described(g: &Graph, file: &str, kind: EdgeKind, name: Option<&str>) -> Vec<String> {
    let from = |n: &::shared_model::Node| n.file_path == file && name.is_none_or(|w| n.name == w);
    g.out_of(from, &[kind])
        .into_iter()
        .map(|(_, t)| kind_qn_at(t))
        .collect()
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_is_the_binary_a_manifest_places_with_a_path_of_its_own", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"ripgrep\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[[bin]]\nbench = false\npath = \"crates/core/main.rs\"\nname = \"rg\"\n"),
            ("crates/core/main.rs", "mod flags;\nmod messages;\n\nfn main() {\n    let _ = messages::errored();\n}\n"),
            ("crates/core/messages.rs", "pub fn errored() -> bool {\n    false\n}\n"),
            ("crates/core/flags/mod.rs", "pub mod parse;\npub mod doc;\n\npub enum Category {\n    Input,\n}\n"),
            ("crates/core/flags/parse.rs", "pub fn lookup() -> usize {\n    1\n}\n"),
            ("crates/core/flags/doc.rs", "use crate::flags::Category;\n\npub fn generate() -> usize {\n    crate::flags::parse::lookup()\n}\n"),
            // Namesakes the paths must not reach.
            ("crates/core/flags/doc/parse.rs", "pub fn lookup() -> usize {\n    2\n}\n"),
            ("crates/core/other.rs", "pub fn errored() -> bool {\n    true\n}\npub enum Category {\n    Output,\n}\n"),
        ]);
        let doc = "crates/core/flags/doc.rs";
        assert_eq!(
            described(&g, doc, EdgeKind::Calls, Some("generate")),
            ["function lookup crates/core/flags/parse.rs:1"]
        );
        assert_eq!(
            described(&g, doc, EdgeKind::Imports, None),
            ["enum Category crates/core/flags/mod.rs:4"]
        );
        let main = described(&g, "crates/core/main.rs", EdgeKind::Calls, Some("main"));
        assert_eq!(main, ["function errored crates/core/messages.rs:1"]);
    }),
    ("rit_is_a_package_whose_manifest_writes_its_name_after_an_array", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[workspace]\nmembers = [\"core-lib\"]\n"),
            ("core-lib/Cargo.toml", "[package]\ncategories = [\"asynchronous\", \"network-programming\"]\ndescription = \"Core types\"\nedition = \"2021\"\nname = \"core-lib\"\nversion = \"0.1.0\"\n"),
            ("core-lib/src/lib.rs", "pub mod body;\npub mod other;\n"),
            ("core-lib/src/body.rs", "pub struct Body;\n\n#[cfg(test)]\nmod tests {\n    use crate::body::Body;\n}\n"),
            ("core-lib/src/other.rs", "pub struct Body;\n"),
        ]);
        let imports = described(&g, "core-lib/src/body.rs", EdgeKind::Imports, None);
        assert_eq!(imports, ["struct Body core-lib/src/body.rs:1"]);
    }),
];
