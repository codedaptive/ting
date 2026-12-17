// codechi:test zit
use super::{find_go_module_for_import, GoModule};

fn module(path: &str, dir: &str) -> GoModule {
    GoModule { module_path: path.into(), root_dir: dir.into() }
}

#[test]
fn longest_bounded_prefix_wins_and_stdlib_is_not_a_module() {
    // Fork go-module.ts:58-70.
    let modules = [module("example.com/app", ""), module("example.com/app/tools", "tools")];
    assert_eq!(find_go_module_for_import("example.com/app", &modules, None).map(|m| m.root_dir), Some("".into()));
    assert_eq!(find_go_module_for_import("example.com/app/tools/cmd", &modules, None).map(|m| m.root_dir), Some("tools".into()));
    assert_eq!(find_go_module_for_import("example.com/application", &modules, None).map(|m| m.root_dir), None);
    assert_eq!(find_go_module_for_import("net/http", &modules, None).map(|m| m.root_dir), None);
}

#[test]
fn equal_module_paths_prefer_own_even_when_not_discovered() {
    // Fork go-module.ts:64-67.
    let modules = [module("example.com/app", ""), module("example.com/app", "other")];
    let own = module("example.com/app", "_examples/app");
    assert_eq!(find_go_module_for_import("example.com/app/x", &modules, Some(&own)).map(|m| m.root_dir), Some("_examples/app".into()));
}
