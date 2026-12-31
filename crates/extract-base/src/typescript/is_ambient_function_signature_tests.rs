// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:145-183: which bodiless function signatures are declarations.
use super::is_ambient_function_signature::is_ambient_function_signature;
use super::parse_tsjs::{first_of_kind, parse};

fn ambient(path: &str, source: &str) -> bool {
    let tree = parse("typescript", source);
    is_ambient_function_signature(first_of_kind(tree.root_node(), "function_signature"), path)
}

#[test]
fn declared_and_global_functions() {
    assert!(ambient("a.ts", "declare function f(): void;"));
    assert!(ambient("a.ts", "declare global { function g(): void; }"));
}

#[test]
fn declaration_file_functions_any_extension_and_case() {
    for path in ["a.d.ts", "a.d.mts", "a.d.cts", "A.D.TS"] {
        assert!(ambient(path, "function f(x: number): string;"), "{path}");
    }
    assert!(ambient("a.d.ts", "declare module 'x' { function f(): void; }"));
}

#[test]
fn overloads_namespaces_and_augmentations_are_not() {
    assert!(!ambient("a.ts", "function f(x: number): string; function f(x: number) { return ''; }"));
    assert!(!ambient("a.d.ts", "declare namespace N { function f(): void; }"));
    assert!(!ambient("a.ts", "declare module 'x' { function f(): void; }"));
}

#[test]
fn other_nodes_are_not() {
    let source = "declare function f(): void;";
    let tree = parse("typescript", source);
    assert!(!is_ambient_function_signature(first_of_kind(tree.root_node(), "ambient_declaration"), "a.d.ts"));
}
