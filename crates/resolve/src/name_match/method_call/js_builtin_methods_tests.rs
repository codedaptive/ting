// codechi:test zut
//! The JS method names a receiver-name guess never takes.

use super::js_builtin_methods::JS_BUILTIN_METHODS;

#[test]
fn zut_holds_the_forks_108_names_once_each() {
    // js-builtins.ts:23-46 lists 108 names, none twice.
    let mut names = JS_BUILTIN_METHODS.to_vec();
    names.sort_unstable();
    names.dedup();
    assert_eq!((JS_BUILTIN_METHODS.len(), names.len()), (108, 108));
}

#[test]
fn zut_runtime_methods_are_on_it_and_project_names_are_not() {
    for name in ["push", "get", "then", "addEventListener", "json", "formData", "subarray"] {
        assert!(JS_BUILTIN_METHODS.contains(&name), "{name}");
    }
    for name in ["update", "cancel", "save", "render", "string", "hasOwnProperty"] {
        assert!(!JS_BUILTIN_METHODS.contains(&name), "{name}");
    }
}
