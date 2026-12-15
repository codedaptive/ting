use extract_base_context::contracts::language;
use extract_probes::memory_walk;
use extract_base::{dart::DartExtractor, javascript::JavaScriptExtractor, lua::LuaExtractor};
use extract_base::{luau::LuauExtractor, python::PythonExtractor, rust::RustExtractor, swift::SwiftExtractor};
use extract_base::typescript::TypeScriptExtractor;
use shared_model::Language::*;

#[test]
fn built_in_grammars() {
    language(&DartExtractor, Dart, "a.dart", "class A { void run() {} }", memory_walk);
    for kind in [Javascript, Jsx] {
        language(&JavaScriptExtractor { language: kind }, kind, "a.js", "export function run() { return 'é'; }", memory_walk);
    }
    for kind in [Typescript, Tsx] {
        language(&TypeScriptExtractor { language: kind }, kind, "a.ts", "import 'mod'; export function run(n: number) { return f(n); }", memory_walk);
    }
    language(&LuaExtractor, Lua, "a.lua", "function run(n) return n end", memory_walk);
    language(&LuauExtractor, Luau, "a.luau", "export type A = { n: number }", memory_walk);
    language(&PythonExtractor, Python, "a.py", "def run():\n    return '😀'\n", memory_walk);
    language(&RustExtractor, Rust, "a.rs", "pub fn run() { print!(\"é\"); }", memory_walk);
    language(&SwiftExtractor, Swift, "a.swift", "public func run() {}\n", memory_walk);
}

#[test]
fn native_walker_contract() {
    use extract_base_context::contracts::{walker, SOURCE};
    use extract_base::tree_sitter::extract_tree_sitter_with;
    use extract_base_context::ExtractCancel;
    use extract_base::KernelError;
    use extract_probes::{OnFile, Ts};
    let token = ExtractCancel::new();
    let adapter = Ts(Box::new(OnFile(walker)));
    let result = extract_tree_sitter_with("example.ts", SOURCE, &adapter, &token, 7, true, None);
    assert!(token.is_set());
    assert_eq!(result.unwrap_err(), KernelError::Cancelled);
}
