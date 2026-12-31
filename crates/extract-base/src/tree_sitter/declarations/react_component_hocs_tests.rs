// codechi:test zut
//! `REACT_COMPONENT_HOCS`: the React wrappers whose result is itself a component (f2b04c92 tree-sitter.ts:60).

use super::REACT_COMPONENT_HOCS;

// tree-sitter.ts:60: `forwardRef` and `memo`, bare and through `React`.
#[test]
fn the_component_hocs_are_forward_ref_and_memo_bare_and_qualified() {
    let mut hocs = REACT_COMPONENT_HOCS;
    hocs.sort_unstable();
    assert_eq!(hocs, ["React.forwardRef", "React.memo", "forwardRef", "memo"]);
}

// tree-sitter.ts:60: membership is by exact callee text; other wrappers and other spellings are not components.
#[test]
fn other_wrappers_are_not_component_hocs() {
    assert!(["useCallback", "lazy", "React.lazy", "Memo", "react.memo"].iter().all(|c| !REACT_COMPONENT_HOCS.contains(c)));
}
