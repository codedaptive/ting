// codechi:test zit
use super::pair_brackets::pair_brackets;
use super::read_fns::read_fns;

#[test]
fn a_function_with_a_body_is_read_with_its_generics_and_where_clause() {
    let code = "fn f<T: A>(x: T) -> u8 where T: B { 1 }\nfn g(); fn h(a: [u8; 2]) {}";
    let fns = read_fns(code, &pair_brackets(code));
    assert_eq!(fns.len(), 2);
    let f = &fns[0];
    assert_eq!((f.at, f.generics.as_str(), f.where_clause.trim()), (0, "T: A", "T: B"));
    assert_eq!((f.from, f.params_end, f.body, f.to), (10, 15, 34, 38));
    assert_eq!(&code[fns[1].from..=fns[1].params_end], "(a: [u8; 2])");
}

#[test]
fn a_fn_type_or_pointer_is_no_function() {
    let code = "type F = fn(u8) -> u8; struct S { f: fn() }";
    assert!(read_fns(code, &pair_brackets(code)).is_empty());
}
