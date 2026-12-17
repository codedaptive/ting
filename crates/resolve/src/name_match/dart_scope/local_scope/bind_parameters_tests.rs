// codechi:test zit
//! `bind_parameters` binds parameter lists in their bodies and `for` heads in their loops.

use std::collections::HashSet;

use super::bind_parameters::bind_parameters;
use super::match_brackets::match_brackets;

type Bound = Vec<(String, usize, usize, bool)>;

fn bound(code: &str) -> (Bound, HashSet<usize>) {
    let bytes = code.as_bytes();
    let mut binds = Vec::new();
    let mut bind = |name: &[u8], start: usize, end: usize, function: bool| {
        binds.push((String::from_utf8(name.to_vec()).unwrap(), start, end, function));
    };
    let lists = bind_parameters(bytes, &match_brackets(bytes), &mut bind);
    (binds, lists)
}

// Fork dart-local-scope.ts:170-176: a function's parameter is bound in its body.
#[test]
fn zit_parameter_binds_in_the_body() {
    let (binds, lists) = bound("void f(int a) {\n  a;\n}");
    assert_eq!(binds, [("a".to_owned(), 14, 21, false)]);
    assert_eq!(lists, HashSet::from([6]));
}

// Fork dart-local-scope.ts:163-167: a `for` head's variable is bound from the head to the loop's end.
#[test]
fn zit_for_variable_binds_in_the_loop() {
    let (binds, lists) = bound("for (var i = 0; i < n; i++) { }");
    assert_eq!(binds, [("i".to_owned(), 4, 30, false)]);
    assert_eq!(lists, HashSet::from([4]));
}

// Fork dart-local-scope.ts:158,172: a closure's `=> …` body, from its `=>` to its `;`, is its parameters' scope.
#[test]
fn zit_arrow_body_binds_its_parameters() {
    let (binds, _) = bound("(x) => x + 1;");
    assert_eq!(binds, [("x".to_owned(), 4, 12, false)]);
}

// Fork dart-local-scope.ts:169: a control-flow group holds an expression.
#[test]
fn zit_control_flow_group_binds_nothing() {
    let (binds, lists) = bound("if (a) { }");
    assert!(binds.is_empty());
    assert!(lists.is_empty());
}

// Fork dart-local-scope.ts:177-179: a function declared in a block binds its name to the block's end.
#[test]
fn zit_local_function_binds_its_name() {
    let (binds, _) = bound("void f() {\n  int make() => 2;\n}");
    assert_eq!(binds, [("make".to_owned(), 17, 30, true)]);
}

// Fork dart-local-scope.ts:174,189-191: a `super(x)` call in an initializer list binds nothing.
#[test]
fn zit_initializer_call_binds_nothing() {
    let (binds, _) = bound("A(int y) : super(y) { }");
    assert_eq!(binds, [("y".to_owned(), 9, 22, false)]);
}
