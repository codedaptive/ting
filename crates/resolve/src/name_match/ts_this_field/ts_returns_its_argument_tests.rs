// codechi:test rit
use super::ts_returns_its_argument::ts_returns_its_argument;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

/// Whether method `name`, declared on line 2 of `source` with `signature`, returns its argument.
fn returns(source: &str, name: &str, signature: Option<&str>) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.ts", source);
    let mut method = node("m", NodeKind::Method, name, &format!("Base::{name}"), "a.ts", Language::Typescript, 2);
    method.signature = signature.map(str::to_owned);
    ts_returns_its_argument(&method, &ctx)
}

// Fork name-matcher.ts:30721,30729-30735: vscode's `_register<T extends IDisposable>(o: T): T`.
#[test]
fn zut_pass_through_returns_argument() {
    assert!(returns("class Base {\n _register<T extends IDisposable>(o: T): T {\n}\n", "_register", Some("(o: T): T")));
    assert!(returns("class Base {\n add<const T>(o: T): T {\n}\n", "add", Some(" (o: T): T ")));
}
// Fork :30721,30731: the type returned must be the parameter's.
#[test]
fn zut_other_return_type_does_not() {
    assert!(!returns("class Base {\n box<T>(o: T): Box {\n}\n", "box", Some("(o: T): Box")));
    assert!(!returns("class Base {\n box<T>(o: T): T {\n}\n", "box", None));
    assert!(!returns("class Base {\n pair<T>(a: T, b: T): T {\n}\n", "pair", Some("(a: T, b: T): T")));
}
// Fork :30733-30735: the type must be the method's own type parameter, found in its first three lines.
#[test]
fn zut_type_not_a_method_parameter_does_not() {
    assert!(!returns("class Base<T> {\n keep(o: T): T {\n}\n", "keep", Some("(o: T): T")));
    assert!(returns("class Base {\n @dec()\n\n keep<T>(o: T): T {\n}\n", "keep", Some("(o: T): T")));
    assert!(!returns("class Base {\n @dec()\n\n\n keep<T>(o: T): T {\n}\n", "keep", Some("(o: T): T")));
    assert!(returns("class Base {\n keep\n <T>(o: T): T {\n}\n", "keep", Some("(o: T): T")));
}
// Fork :30735: the name stands alone, `T` whole: `_keep<T` is not `keep<T`, nor `keep<TT` `keep<T`.
#[test]
fn zut_name_and_type_are_whole_tokens() {
    assert!(!returns("class Base {\n _keep<T>(o: T): T {}\n}\n", "keep", Some("(o: T): T")));
    assert!(!returns("class Base {\n keep<TT>(o: T): T {}\n}\n", "keep", Some("(o: T): T")));
}
