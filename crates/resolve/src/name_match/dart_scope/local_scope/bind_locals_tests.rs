// codechi:test zit
//! `bind_locals` binds the locals a block declares.

use std::collections::HashSet;

use super::bind_locals::bind_locals;
use super::match_brackets::match_brackets;

fn bound(code: &str, parameter_lists: &[usize]) -> Vec<(String, usize, usize)> {
    let bytes = code.as_bytes();
    let mut binds = Vec::new();
    let mut bind = |name: &[u8], start: usize, end: usize, function: bool| {
        assert!(!function);
        binds.push((String::from_utf8(name.to_vec()).unwrap(), start, end));
    };
    let lists = parameter_lists.iter().copied().collect::<HashSet<_>>();
    bind_locals(bytes, &match_brackets(bytes), &lists, &mut bind);
    binds
}

// Fork dart-local-scope.ts:344-346: a block's `var value = …` is bound from its name to the block's end.
#[test]
fn zit_block_local_binds_to_the_block_end() {
    assert_eq!(bound("void f() {\n  var value = make();\n}", &[]), [("value".to_owned(), 17, 33)]);
}

// Fork dart-local-scope.ts:330,342: a field and a top-level variable are not locals.
#[test]
fn zit_fields_and_top_level_variables_do_not_bind() {
    assert!(bound("class C {\n  final value = 1;\n}", &[]).is_empty());
    assert!(bound("final value = 1;", &[]).is_empty());
}

// Fork dart-local-scope.ts:336-342,349-350: a pattern variable binds in the block around its `case`.
#[test]
fn zit_case_variable_binds_in_the_switch_block() {
    let code = "void f(o) {\n  switch (o) {\n    case Foo(:final v):\n  }\n}";
    let switch_close = code.rfind("  }").unwrap() + 2;
    assert_eq!(bound(code, &[6]), [("v".to_owned(), 41, switch_close)]);
}

// Fork dart-local-scope.ts:338-339: a `final x` in a parameter list is the parameter, not a local.
#[test]
fn zit_parameter_list_pattern_does_not_bind() {
    assert!(bound("void f() {\n  g((final x) => x);\n}", &[15]).is_empty());
}

// Fork dart-local-scope.ts:353-359: a destructuring declaration binds each name.
#[test]
fn zit_destructuring_binds_each_name() {
    assert_eq!(bound("{ final (a, b) = pair; }", &[]), [("a".to_owned(), 2, 23), ("b".to_owned(), 2, 23)]);
}
