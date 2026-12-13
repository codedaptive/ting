//! One fixture per kernel language, its canonical extraction, and its golden file.

use std::path::PathBuf;

use serde_json::Value;
use crate::golden_case::{canon, golden_path};
use extract_kernel::extract_file;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;

/// (language, fixture file under `fixtures/`). The fixtures are the fork's `__tests__/fixtures/kernel-parity`
/// files at f2b04c92, except TypeScript (`factory-closure-ts/src/services/metric-service.ts`: the kernel-parity
/// set has no `.ts`) and JSX (`torture.jsx` is a copy of `torture.js`: the fork has no `.jsx` fixture, and the
/// kernel reads both with the same grammar and walker). C and C++ use the macro torture files here; the general C
/// and C++ torture files are `PREPARSE_CASES`.
pub const CASES: [(Language, &str); 20] = [
    (Language::Typescript, "metric-service.ts"),
    (Language::Tsx, "torture.tsx"),
    (Language::Javascript, "torture.js"),
    (Language::Jsx, "torture.jsx"),
    (Language::Java, "Torture.java"),
    (Language::Python, "torture.py"),
    (Language::Go, "torture.go"),
    (Language::C, "torture-macros.c"),
    (Language::Cpp, "torture-macros-ctors.cpp"),
    (Language::Rust, "torture.rs"),
    (Language::Csharp, "Torture.cs"),
    (Language::Ruby, "torture.rb"),
    (Language::Php, "torture.php"),
    (Language::Swift, "torture.swift"),
    (Language::Kotlin, "torture.kt"),
    (Language::R, "torture.R"),
    (Language::Lua, "torture.lua"),
    (Language::Luau, "torture.luau"),
    (Language::Scala, "torture.scala"),
    (Language::Dart, "torture.dart"),
];

/// The fork's kernel-parity torture files for C and C++ (f2b04c92), which parse clean only after the `preParse`
/// blanking `extract_file` applies: without it the kernel defers them. Their goldens are this crate's own output
/// (the fork's test compares its kernel with its wasm extractor and pins no file of expected output).
pub const PREPARSE_CASES: [(Language, &str); 3] =
    [(Language::C, "torture.c"), (Language::Cpp, "torture.cpp"), (Language::Cpp, "torture.hpp")];

fn dir(sub: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extract/tests/extract").join(sub)
}

/// The fixture `fixture`, extracted as `language` with its file name as the path; panics on a kernel error.
pub fn extract_case(language: Language, fixture: &str) -> (String, ExtractionResult) {
    let content = std::fs::read_to_string(dir("fixtures").join(fixture)).expect("fixture");
    let result = extract_file(fixture, &content, language).unwrap_or_else(|e| panic!("{fixture}: {e}"));
    (fixture.to_string(), result)
}

/// Checks that hold for any fixture whatever its golden says: one file node, first, named for the fixture; every
/// node carries the call's path and language; every `contains` edge joins two nodes of the result.
pub fn check_shape(fixture: &str, language: Language, result: &ExtractionResult) {
    assert_eq!(result.nodes[0].kind, NodeKind::File, "{fixture}: file node first");
    assert_eq!(result.nodes[0].id, format!("file:{fixture}"));
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::File).count(), 1, "{fixture}");
    assert!(result.nodes.len() >= 3, "{fixture}: only {} nodes", result.nodes.len());
    assert!(result.nodes.iter().all(|n| n.file_path == fixture && n.language == language), "{fixture}");
    let ids: std::collections::HashSet<&str> = result.nodes.iter().map(|n| n.id.as_str()).collect();
    for edge in result.edges.iter().filter(|e| e.kind.as_str() == "contains") {
        assert!(ids.contains(edge.source.as_str()) && ids.contains(edge.target.as_str()), "{fixture}: {edge:?}");
    }
}

/// The fixture's extraction compared with its golden, after the shape checks.
pub fn assert_matches_golden(language: Language, fixture: &str) {
    let (fixture, result) = extract_case(language, fixture);
    check_shape(&fixture, language, &result);
    let golden = std::fs::read_to_string(golden_path(&fixture)).unwrap_or_else(|e| panic!("{fixture} golden: {e}"));
    let want: Value = serde_json::from_str(&golden).expect("golden JSON");
    let got = canon(&result);
    for key in ["nodes", "edges", "unresolvedReferences", "errors"] {
        assert_eq!(got[key], want[key], "{fixture}: {key} differ from the golden");
    }
}
