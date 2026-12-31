// codechi:test rit
//! `extract_body_callable` through a native TypeScript extraction of one function body (f2b04c92
//! tree-sitter.ts:7637-7706).

use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::members_types::native_fixture::Native;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

const BODY: &str = "function outer() {
  function inner() { a(); }
  const onPress = useCallback(() => { b(); }, []);
  const run = Effect.fn(\"x\")(function* () { c(); });
  const handleClear = () => { d(); };
  const { picked } = () => { f(); };
  items.map(() => { e(); });
}
";

fn extract() -> ExtractionResult {
    let native = Native {
        functions: &["function_declaration", "arrow_function", "function_expression", "generator_function"],
        ..Native::bound("typescript", Language::Typescript)
    };
    extract_tree_sitter("src/probe.ts", BODY, &native)
}

/// The calls owned by the single function named `owner`.
fn calls<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<&'a str> {
    let ids: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.name == owner && n.kind == NodeKind::Function)
        .map(|n| n.id.as_str())
        .collect();
    assert_eq!(ids.len(), 1, "{owner} must be one function: {:?}", result.nodes);
    result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == ids[0] && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| r.reference_name.as_str())
        .collect()
}

// Pinned (tree-sitter.ts:7662-7667): a named nested function is its own node, owning its calls.
#[test]
fn named_nested_function_owns_its_calls() {
    assert_eq!(calls(&extract(), "inner"), ["a"]);
}

// Pinned (tree-sitter.ts:7678-7682): a React handler hook's function is named by the declarator binding the hook.
#[test]
fn react_handler_hook_function_is_named_by_its_binding() {
    assert_eq!(calls(&extract(), "onPress"), ["b"]);
}

// Pinned (tree-sitter.ts:7688-7692): a curried wrapper's function is named by the declarator binding the wrapper.
#[test]
fn curried_wrapper_function_is_named_by_its_binding() {
    assert_eq!(calls(&extract(), "run"), ["c"]);
}

// Pinned (tree-sitter.ts:7701-7704): a function a simple declarator binds whole is named by the declarator.
#[test]
fn declarator_bound_function_is_named_by_its_declarator() {
    assert_eq!(calls(&extract(), "handleClear"), ["d"]);
}

// Pinned (tree-sitter.ts:7705-7706): any other anonymous function keeps its calls with the enclosing owner.
#[test]
fn other_anonymous_functions_keep_their_calls_with_the_owner() {
    let result = extract();
    let outer = calls(&result, "outer");
    assert!(outer.contains(&"e") && outer.contains(&"f"), "{outer:?}");
    assert!(!["a", "b", "c", "d"].iter().any(|n| outer.contains(n)), "{outer:?}");
}
