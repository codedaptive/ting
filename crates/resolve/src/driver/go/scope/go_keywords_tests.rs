// codechi:test zut
use super::go_keywords;

#[test]
fn finds_standalone_keywords_only() {
    // Fork name-matcher.ts:3502, 3518: `(?<![\w.])func\b`.
    assert_eq!(go_keywords("func f() { x := func() {} }", "func"), vec![0, 16]);
    assert_eq!(go_keywords("myfunc funcs x.func", "func"), Vec::<usize>::new());
    assert_eq!(go_keywords("(var x)", "var"), vec![1]);
}
