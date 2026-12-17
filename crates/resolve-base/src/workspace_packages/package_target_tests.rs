// codechi:test zut
//! A package target must stay inside its package.

use super::package_target::package_target;

#[test]
fn a_target_inside_the_package_is_project_relative() {
    assert_eq!(
        package_target("packages/ui", "./src/index.ts").as_deref(),
        Some("packages/ui/src/index.ts")
    );
    assert_eq!(
        package_target("", "dist/index.js").as_deref(),
        Some("dist/index.js")
    );
    assert_eq!(
        package_target("p", " ./a/../b.js ").as_deref(),
        Some("p/b.js")
    );
}

#[test]
fn empty_escaping_and_absolute_targets_are_none() {
    assert_eq!(package_target("p", ""), None);
    assert_eq!(package_target("p", "../other/x.js"), None);
    assert_eq!(package_target("p", "./a/../../x.js"), None);
    assert_eq!(package_target("p", "/abs/x.js"), None);
}
