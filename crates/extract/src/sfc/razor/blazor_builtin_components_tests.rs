// codechi:test zut
use super::BLAZOR_BUILTIN_COMPONENTS;

#[test]
fn holds_the_framework_components_once_each() {
    let mut names = BLAZOR_BUILTIN_COMPONENTS.to_vec();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), BLAZOR_BUILTIN_COMPONENTS.len());
    assert!(BLAZOR_BUILTIN_COMPONENTS.contains(&"EditForm") && BLAZOR_BUILTIN_COMPONENTS.contains(&"Microsoft"));
}
