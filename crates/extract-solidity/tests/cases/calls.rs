use crate::*;

#[test]
fn imports_name_files_and_ignore_empty_paths() {
    let r = run(r#"import "./A.sol"; import {B} from './B.sol'; import * as Lib from "./C.sol"; import "";"#);
    let imports: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| n.name.as_str()).collect();
    assert_eq!(imports, ["./A.sol", "./B.sol", "./C.sol"]);
    assert_eq!(references(&r, EdgeKind::Imports).len(), 3);
}

#[test]
fn invocations_emit_revert_and_modifiers_are_calls() {
    let r = run("contract C { event Paid(); error No(); modifier auth() { _; } function pay() public auth { log(); emit Paid(); revert No(); } }");
    let calls = references(&r, EdgeKind::Calls);
    for name in ["log", "Paid", "No", "auth"] {
        assert!(calls.iter().any(|c| c.reference_name == name), "{name}: {calls:?}");
    }
}

#[test]
fn interfaces_libraries_and_value_types_have_distinct_kinds() {
    let r = run("interface IVault { function f() external; } library Math {} type Price is uint256;");
    named(&r, NodeKind::Interface, "IVault").unwrap();
    named(&r, NodeKind::Class, "Math").unwrap();
    named(&r, NodeKind::TypeAlias, "Price").unwrap();
}

#[test]
fn callable_signatures_preserve_visibility_mutability_and_returns() {
    let r = run("contract C { constructor(address token) {} modifier auth() { _; } function f(uint a) external view returns (bool) {} function g() private {} function h() internal {} function i() public {} }");
    for (name, visibility) in
        [("f", Visibility::Public), ("g", Visibility::Private), ("h", Visibility::Internal), ("i", Visibility::Public)]
    {
        assert_eq!(named(&r, NodeKind::Method, name).unwrap().visibility, Some(visibility));
    }
    for (name, signature) in
        [("f", "(uint a) external view returns (bool)"), ("auth", "()"), ("constructor", "(address token)")]
    {
        assert_eq!(named(&r, NodeKind::Method, name).unwrap().signature.as_deref(), Some(signature));
    }
}
