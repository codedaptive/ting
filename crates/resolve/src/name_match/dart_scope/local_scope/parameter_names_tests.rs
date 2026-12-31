// codechi:test zut
//! `parameter_names` reads the names a parameter list declares.

use super::parameter_names::parameter_names;

fn names(list: &str) -> Vec<String> {
    parameter_names(list.as_bytes()).into_iter().map(|n| String::from_utf8(n).unwrap()).collect()
}

// Fork dart-local-scope.ts:253-273: typed, `this.`, defaulted and optional parameters.
#[test]
fn zit_typed_and_optional_parameters() {
    assert_eq!(names("Ref ref, {required this.create, int count = 0}"), ["ref", "create", "count"]);
    assert_eq!(names("[String? label]"), ["label"]);
}

// Fork dart-local-scope.ts:256,260-269: annotations go, and an old-style function parameter is named before its list.
#[test]
fn zit_annotations_and_function_parameters() {
    assert_eq!(names("@Default(1) int n, void cb(int x)"), ["n", "cb"]);
}

// Fork dart-local-scope.ts:250-251: untyped closure parameters and a switch arm's pattern.
#[test]
fn zit_untyped_and_pattern_parameters() {
    assert_eq!(names("create, {name, dependencies}"), ["create", "name", "dependencies"]);
    assert_eq!(names(":final value"), ["value"]);
}
