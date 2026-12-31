// codechi:test zut
//! React's built-in hooks, matched exactly.

use super::is_react_hook::is_react_hook;

#[test]
fn zut_each_of_the_ten_react_hooks_is_one() {
    // index.ts:138-141.
    for hook in [
        "useState",
        "useEffect",
        "useContext",
        "useReducer",
        "useCallback",
        "useMemo",
        "useRef",
        "useLayoutEffect",
        "useImperativeHandle",
        "useDebugValue",
    ] {
        assert!(is_react_hook(hook), "{hook}");
    }
}

#[test]
fn zut_a_user_hook_another_case_and_a_bare_use_are_not() {
    for name in ["useMyHook", "UseState", "usestate", "use"] {
        assert!(!is_react_hook(name), "{name}");
    }
}
