// codechi:test rit
//! The fork's JS built-in and external-reference gate through `resolve_one`.

use super::ReferenceResolver;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

fn answer(
    language: Language,
    name: &str,
    kind: ReferenceKind,
    target_kind: NodeKind,
    target_name: &str,
    qualified_name: &str,
    source: &str,
) -> Option<String> {
    let mut ctx = context_of(vec![node(
        "target", target_kind, target_name, qualified_name, "src/Map.js", language, 1,
    )]);
    ctx.add_file("src/main.js", source);
    let r = uref("caller", name, kind, "src/main.js", language, 2);
    ReferenceResolver::new(&ctx).resolve_one(&r).map(|found| found.target_node_id)
}

fn call(language: Language, name: &str, target_name: &str, qualified_name: &str) -> Option<String> {
    answer(language, name, EdgeKind::Calls.into(), NodeKind::Method, target_name, qualified_name, "\ncall();\n")
}

// Qualified-name matching can bind these calls before receiver-name guessing.
#[test]
fn zut_console_log_call_is_dropped_before_qualified_match() {
    assert_eq!(call(Language::Javascript, "console.log", "log", "console.log"), None);
}

#[test]
fn zut_math_max_call_is_dropped_before_qualified_match() {
    assert_eq!(call(Language::Typescript, "Math.max", "max", "Math.max"), None);
}

#[test]
fn zut_json_parse_call_is_dropped_before_qualified_match() {
    assert_eq!(call(Language::Tsx, "JSON.parse", "parse", "JSON.parse"), None);
}

#[test]
fn zut_gate_before_claiming_framework_resolves() {
    use crate::frameworks::{test_support::Stub, FrameworkRegistry};
    use ::resolve_base::types::{ResolvedBy, ResolvedRef};
    use std::sync::Arc;

    let r = uref("caller", "console.log", EdgeKind::Calls.into(), "src/main.js", Language::Javascript, 2);
    let ctx = context_of(vec![node("target", NodeKind::Method, "log", "console.log", "src/main.js", Language::Javascript, 1)]);
    let framework = Arc::new(Stub {
        languages: Some(vec![Language::Javascript]),
        claims: true,
        answer: Some(ResolvedRef::new(&r, "target", 1.0, ResolvedBy::Framework)),
        ..Default::default()
    });
    let mut registry = FrameworkRegistry::default();
    registry.register(framework.clone());
    let resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
    framework.log.lock().unwrap().clear();

    assert_eq!(resolver.resolve_one(&r), None);
    assert!(framework.log.lock().unwrap().is_empty());
}

#[test]
fn zut_gate_before_function_value_resolution() {
    let mut ctx = context_of(vec![node("target", NodeKind::Function, "useState", "useState", "src/main.js", Language::Jsx, 1)]);
    ctx.add_file("src/main.js", "function useState() {}\nconsume(useState);\n");
    let r = uref("caller", "useState", ReferenceKind::FunctionRef, "src/main.js", Language::Jsx, 2);
    assert_eq!(ReferenceResolver::new(&ctx).resolve_one(&r), None);
}

macro_rules! dropped_function {
    ($test:ident, $language:expr, $name:literal) => {
        #[test]
        fn $test() {
            assert_eq!(answer($language, $name, EdgeKind::Calls.into(), NodeKind::Function, $name, $name, "\ncall();\n"), None);
        }
    };
}

dropped_function!(zut_react_use_state, Language::Jsx, "useState");
dropped_function!(zut_react_use_effect, Language::Jsx, "useEffect");
dropped_function!(zut_react_use_context, Language::Jsx, "useContext");
dropped_function!(zut_react_use_reducer, Language::Jsx, "useReducer");
dropped_function!(zut_react_use_callback, Language::Jsx, "useCallback");
dropped_function!(zut_react_use_memo, Language::Jsx, "useMemo");
dropped_function!(zut_react_use_ref, Language::Jsx, "useRef");
dropped_function!(zut_react_use_layout_effect, Language::Jsx, "useLayoutEffect");
dropped_function!(zut_react_use_imperative_handle, Language::Jsx, "useImperativeHandle");
dropped_function!(zut_react_use_debug_value, Language::Jsx, "useDebugValue");
dropped_function!(zut_arkts_resource, Language::Arkts, "$r");
dropped_function!(zut_arkts_rawfile, Language::Arkts, "$rawfile");

#[test]
fn zut_imported_react_hook_is_still_dropped() {
    assert_eq!(answer(Language::Jsx, "useState", EdgeKind::Calls.into(), NodeKind::Function, "useState", "useState", "import { useState } from './Map';\nuseState();\n"), None);
}

#[test]
fn zut_python_console_log_is_kept() {
    assert_eq!(call(Language::Python, "console.log", "log", "console.log").as_deref(), Some("target"));
}

#[test]
fn zut_user_log_call_is_kept() {
    assert_eq!(answer(Language::Javascript, "log", EdgeKind::Calls.into(), NodeKind::Function, "log", "log", "\nlog();\n").as_deref(), Some("target"));
}

#[test]
fn zut_user_hook_is_kept() {
    assert_eq!(answer(Language::Jsx, "useMyHook", EdgeKind::Calls.into(), NodeKind::Function, "useMyHook", "useMyHook", "\nuseMyHook();\n").as_deref(), Some("target"));
}

macro_rules! bare_map {
    ($test:ident, $language:expr) => {
        #[test]
        fn $test() {
            assert_eq!(answer($language, "Map", EdgeKind::Calls.into(), NodeKind::Class, "Map", "Map", "\nnew Map();\n"), None);
        }
    };
}

bare_map!(zut_unimported_map_javascript, Language::Javascript);
bare_map!(zut_unimported_map_typescript, Language::Typescript);
bare_map!(zut_unimported_map_tsx, Language::Tsx);
bare_map!(zut_unimported_map_jsx, Language::Jsx);
bare_map!(zut_unimported_map_vue, Language::Vue);
bare_map!(zut_unimported_map_svelte, Language::Svelte);
bare_map!(zut_unimported_map_astro, Language::Astro);
bare_map!(zut_unimported_map_arkts, Language::Arkts);

#[test]
fn zut_imported_map_is_kept() {
    assert_eq!(answer(Language::Javascript, "Map", EdgeKind::Calls.into(), NodeKind::Class, "Map", "Map", "import Map from './Map';\nnew Map();\n").as_deref(), Some("target"));
}

#[test]
fn zut_extends_error_is_dropped() {
    assert_eq!(answer(Language::Javascript, "Error", EdgeKind::Extends.into(), NodeKind::Class, "Error", "Error", "\nclass Mine extends Error {}\n"), None);
}

#[test]
fn zut_user_my_console_log_is_kept() {
    let mut ctx = context_of(vec![
        node("logger", NodeKind::Class, "Logger", "Logger", "src/logger.js", Language::Javascript, 1),
        node("method", NodeKind::Method, "log", "Logger::log", "src/logger.js", Language::Javascript, 2),
    ]);
    ctx.add_file("src/main.js", "const myConsole = new Logger();\nmyConsole.log();\n");
    let r = uref("caller", "myConsole.log", EdgeKind::Calls.into(), "src/main.js", Language::Javascript, 2);
    assert_eq!(ReferenceResolver::new(&ctx).resolve_one(&r).map(|found| found.target_node_id).as_deref(), Some("method"));
}
