// codechi:test rit
//! Test-only Tauri command metadata (recovery U3): a Rust `function_item` whose outer attributes include
//! `#[tauri::command]` records that command as its decorator list. Pin: f2b04c92 src/extraction/tree-sitter.ts
//! extractDecoratorsFor 7059-7073.

use super::native_fixture::Native;
use super::observe::extract_checked;
use ::shared::ExtractionResult;
use ::shared::Language;

fn rust_native() -> Native {
    Native {
        functions: &["function_item"],
        ..Native::new("rust", Language::Rust)
    }
}

/// The decorator list of every node named `name`, so a missing node reads as an empty list.
fn decorators_of<'a>(result: &'a ExtractionResult, name: &str) -> Vec<Option<Vec<&'a str>>> {
    result
        .nodes
        .iter()
        .filter(|n| n.name == name)
        .map(|n| {
            n.decorators
                .as_ref()
                .map(|d| d.iter().map(String::as_str).collect())
        })
        .collect()
}

// Pinned (extractDecoratorsFor 7062-7071): the walk over preceding siblings skips line comments, steps past an
// attribute_item that is not the command, and normalizes whitespace in the attribute path, so both functions carry
// exactly `["tauri::command"]`.
#[test]
fn recovery_u3_rust_tauri_command_attribute_sets_the_function_decorators() {
    let source = "#[tauri::command]\n// note\n#[allow(dead_code)]\nfn greet() {}\n#[tauri :: command]\nfn spaced() {}\n";
    let result = extract_checked("src/main.rs", source, &rust_native());
    assert_eq!(decorators_of(&result, "greet"), [Some(vec!["tauri::command"])]);
    assert_eq!(decorators_of(&result, "spaced"), [Some(vec!["tauri::command"])]);
}

// Pinned (extractDecoratorsFor 7063-7065): the walk stops at the first sibling that is neither a comment nor an
// attribute_item, so a command attribute above a struct does not reach the function after it; an attribute other
// than the command sets nothing.
#[test]
fn guard_recovery_u3_rust_tauri_command_stops_at_a_non_attribute_sibling() {
    let source = "#[tauri::command]\nstruct S;\nfn after() {}\n#[test]\nfn plain() {}\n";
    let result = extract_checked("src/main.rs", source, &rust_native());
    assert_eq!(decorators_of(&result, "after"), [None::<Vec<&str>>]);
    assert_eq!(decorators_of(&result, "plain"), [None::<Vec<&str>>]);
}

// Pinned (extractMethod 2860 calling extractDecoratorsFor, whose Rust branch 7062-7071 tests only the
// `function_item` kind): a command method in an `impl` body has its attribute as a sibling in the
// `declaration_list`, so the method records `["tauri::command"]` as a top-level function does.
#[test]
fn recovery_u3_rust_tauri_command_on_an_impl_method_sets_the_method_decorators() {
    let native = Native {
        classes: &["impl_item"],
        methods: &["function_item"],
        ..Native::new("rust", Language::Rust)
    };
    let source = "struct App;\nimpl App {\n    #[tauri::command]\n    fn open(&self) {}\n}\n";
    let result = extract_checked("src/main.rs", source, &native);
    assert_eq!(decorators_of(&result, "open"), [Some(vec!["tauri::command"])]);
}
