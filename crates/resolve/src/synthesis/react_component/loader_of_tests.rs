// codechi:test zut
use super::loader_of::loader_of;

// 4fdda779 frameworks/react.ts:759-786.

fn loader(text: &str) -> Option<String> {
    loader_of(text)
}

#[test]
fn first_function_argument() {
    assert_eq!(loader(" lazy(() => import('./a')) ").as_deref(), Some("() => import('./a')"));
    assert_eq!(loader("React.lazy<FC>(() => import('./a'))").as_deref(), Some("() => import('./a')"));
}

#[test]
fn through_wrappers_and_before_options() {
    assert_eq!(loader("Loadable(lazy(() => import('./a')))").as_deref(), Some("() => import('./a')"));
    assert_eq!(loader("dynamic(() => import('./a'), { ssr: false })").as_deref(), Some("() => import('./a')"));
}

#[test]
fn options_object_loader() {
    assert_eq!(loader("Loadable({ loader: () => import('./a') })").as_deref(), Some("() => import('./a')"));
}

#[test]
fn conditional_initializer() {
    assert_eq!(loader("IS_DEV ? lazy(() => import('./a')) : null").as_deref(), Some("() => import('./a')"));
}

#[test]
fn call_without_a_function_is_no_loader() {
    assert_eq!(loader("withFallback('Dialog', Inner)"), None);
    assert_eq!(loader("Loadable({ ssr: false })"), None);
}
