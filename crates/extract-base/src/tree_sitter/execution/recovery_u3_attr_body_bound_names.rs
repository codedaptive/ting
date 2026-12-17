// codechi:test rit
//! Test-only names for anonymous functions in a TypeScript body (recovery U3): a function bound directly by a simple
//! declarator, by a React handler hook, or by the second application of a curried wrapper becomes a function node
//! that owns its calls; every other anonymous function stays part of its enclosing function. Pin: f2b04c92
//! src/extraction/tree-sitter.ts visitFunctionBody 7662-7705 with declaratorBoundFunction 7319-7334,
//! reactHookBoundName 7372-7394 (REACT_HANDLER_HOOKS 766) and curriedWrapperBoundName 7418-7459.

use super::native_fixture::Native;
use super::observe::extract_checked;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn typescript_native() -> Native {
    Native {
        functions: &[
            "function_declaration",
            "arrow_function",
            "function_expression",
            "generator_function",
        ],
        ..Native::new("typescript", Language::Typescript)
    }
}

fn function_names(result: &ExtractionResult) -> Vec<&str> {
    let mut names: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Function)
        .map(|n| n.name.as_str())
        .collect();
    names.sort();
    names
}

/// The sorted `calls` refs from every node named `owner`; empty when no such node exists.
fn calls_of<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<&'a str> {
    let ids: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.name == owner)
        .map(|n| n.id.as_str())
        .collect();
    let mut names: Vec<&str> = result
        .unresolved_references
        .iter()
        .filter(|r| {
            ids.contains(&r.from_node_id.as_str())
                && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        })
        .map(|r| r.reference_name.as_str())
        .collect();
    names.sort();
    names
}

// Pinned (visitFunctionBody 7701-7704, declaratorBoundFunction 7328-7333): an arrow or function expression that is
// the whole value of an identifier declarator is a function named by the declarator, and its calls are its own.
#[test]
fn recovery_u3_typescript_declarator_bound_functions_in_a_body_own_their_calls() {
    let source = "function App() {\n  const handleClear = () => { reset(); };\n  const h = function () { tick(); };\n}";
    let result = extract_checked("src/app.ts", source, &typescript_native());
    assert_eq!(function_names(&result), ["App", "h", "handleClear"]);
    assert_eq!(calls_of(&result, "handleClear"), ["reset"]);
    assert_eq!(calls_of(&result, "h"), ["tick"]);
    assert_eq!(calls_of(&result, "App"), Vec::<&str>::new());
}

// Pinned (declaratorBoundFunction 7330-7333): a destructuring name, a value inside a conditional and a parenthesized
// value are not a simple whole-value binding, so the functions stay anonymous and their calls stay with `App`.
#[test]
fn guard_recovery_u3_typescript_unsimple_declarator_bindings_stay_anonymous() {
    let source = "function App() {\n  const [a] = () => { x(); };\n  const t = flag ? () => { y(); } : null;\n  const p = (() => { z(); });\n}";
    let result = extract_checked("src/app.ts", source, &typescript_native());
    assert_eq!(function_names(&result), ["App"]);
    assert_eq!(calls_of(&result, "App"), ["x", "y", "z"]);
}

// Pinned (visitFunctionBody 7678-7682, reactHookBoundName 7381-7393, REACT_HANDLER_HOOKS 766): the first argument of
// `useCallback`, `React.useCallback`, `useEffectEvent` or `useEvent` bound by a declarator is named by it.
#[test]
fn recovery_u3_typescript_react_handler_hooks_name_their_handler() {
    let source = "function App() {\n  const onSave = useCallback(() => { save(); }, []);\n  const onTick = React.useCallback(() => { tick(); }, []);\n  const onFire = useEffectEvent(function () { fire(); });\n  const onEv = useEvent(() => { ev(); });\n}";
    let result = extract_checked("src/app.ts", source, &typescript_native());
    assert_eq!(function_names(&result), ["App", "onEv", "onFire", "onSave", "onTick"]);
    assert_eq!(calls_of(&result, "onSave"), ["save"]);
    assert_eq!(calls_of(&result, "onTick"), ["tick"]);
    assert_eq!(calls_of(&result, "onFire"), ["fire"]);
    assert_eq!(calls_of(&result, "onEv"), ["ev"]);
    let leaked: Vec<&str> = calls_of(&result, "App")
        .into_iter()
        .filter(|c| ["save", "tick", "fire", "ev"].contains(c))
        .collect();
    assert_eq!(leaked, Vec::<&str>::new());
}

// Pinned (reactHookBoundName 7381-7391 and REACT_HANDLER_HOOKS 766, curriedWrapperBoundName 7443): `useMemo` and
// `useEffect` are not handler hooks, a later argument, a hook call that is itself an argument, a generator and a
// look-alike hook name are all rejected, and none of these callees is a call, so every function stays anonymous.
#[test]
fn guard_recovery_u3_typescript_non_handler_hook_functions_stay_anonymous() {
    let source = "function App() {\n  const v = useMemo(() => compute(), []);\n  useEffect(() => { sync(); }, []);\n  const w = useCallback(cb, () => { late(); });\n  const z = wrap(useCallback(() => { inner(); }));\n  const g = useCallback(function* () { gen(); });\n  const k = useCallbackish(() => { odd(); });\n}";
    let result = extract_checked("src/app.ts", source, &typescript_native());
    assert_eq!(function_names(&result), ["App"]);
}

// Pinned (visitFunctionBody 7688-7692, curriedWrapperBoundName 7427-7458): a function or generator passed as the
// first argument of a call whose callee is itself a call is named by the declarator that binds the outer call.
#[test]
fn recovery_u3_typescript_curried_wrapper_arguments_are_named_by_their_declarator() {
    let source = "function App() {\n  const run = Effect.fn(\"Session.run\")(function* () { step(); });\n  const h = connect(map)(() => { draw(); });\n}";
    let result = extract_checked("src/app.ts", source, &typescript_native());
    assert_eq!(function_names(&result), ["App", "h", "run"]);
    assert_eq!(calls_of(&result, "run"), ["step"]);
    assert_eq!(calls_of(&result, "h"), ["draw"]);
}

// Pinned (curriedWrapperBoundName 7450-7454, objectKeyName 3558-3560): when the outer call is a pair's whole value
// the property key names the function, a quoted key with its quotes stripped.
#[test]
fn recovery_u3_typescript_curried_wrapper_in_an_object_pair_is_named_by_its_key() {
    let source = "function make() {\n  return { getMode: wrap(\"m\")(function () { load(); }), \"save-all\": wrap(\"s\")(() => { persist(); }) };\n}";
    let result = extract_checked("src/app.ts", source, &typescript_native());
    assert_eq!(function_names(&result), ["getMode", "make", "save-all"]);
    assert_eq!(calls_of(&result, "getMode"), ["load"]);
    assert_eq!(calls_of(&result, "save-all"), ["persist"]);
}

// Pinned (curriedWrapperBoundName 7437-7456): a single application, an outer call that is an argument, a function
// that is not the first argument and an outer call that is a member receiver are not curried bindings.
#[test]
fn guard_recovery_u3_typescript_uncurried_or_unbound_wrapper_arguments_stay_anonymous() {
    let source = "function App() {\n  const r = wrap(() => { a1(); });\n  run(factory()(() => { a2(); }));\n  const u = factory()(x, () => { a4(); });\n  return factory()(() => { a3(); }).pipe();\n}";
    let result = extract_checked("src/app.ts", source, &typescript_native());
    assert_eq!(function_names(&result), ["App"]);
}
