//! `is_react_hook`: is a name one of React's built-in hooks?

/// The fork's `REACT_HOOKS` (index.ts:138-141).
const REACT_HOOKS: [&str; 10] = [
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
];

/// Whether `name` is exactly one of React's built-in hooks (fork `REACT_HOOKS`, index.ts:138-141). The match is
/// case-sensitive and whole, so a project's own `useMyHook` is not one.
pub fn is_react_hook(name: &str) -> bool {
    REACT_HOOKS.contains(&name)
}
