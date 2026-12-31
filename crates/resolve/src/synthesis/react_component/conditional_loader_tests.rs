// codechi:test zut
use super::conditional_loader::conditional_loader;

// 4fdda779 frameworks/react.ts:788-817.

#[test]
fn the_one_loading_branch() {
    assert_eq!(
        conditional_loader("IS_DEV ? React.lazy(() => import('./a')) : null").as_deref(),
        Some("() => import('./a')")
    );
    assert_eq!(conditional_loader("a ? null : lazy(() => import('./b'))").as_deref(), Some("() => import('./b')"));
}

#[test]
fn both_branches_loading_is_no_one_loader() {
    assert_eq!(conditional_loader("a ? lazy(() => import('./a')) : lazy(() => import('./b'))"), None);
}

#[test]
fn nullish_and_optional_chaining_are_no_conditional() {
    assert_eq!(conditional_loader("a ?? lazy(() => import('./a'))"), None);
    assert_eq!(
        conditional_loader("x?.y ? lazy(() => import('./a')) : null").as_deref(),
        Some("() => import('./a')")
    );
}

#[test]
fn neither_branch_loading_is_none() {
    assert_eq!(conditional_loader("a ? b : c"), None);
}
