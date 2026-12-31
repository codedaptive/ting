// codechi:test zit
use std::collections::BTreeSet;

use super::rust_code_braces::rust_code_braces;
use super::rust_use_scope::RustUseScope;
use super::rust_use_scopes::rust_use_scopes;

fn scopes(text: &str, mods: &[usize]) -> Option<Vec<Option<RustUseScope>>> {
    let kws: Vec<usize> = text.match_indices("use ").map(|(i, _)| i).collect();
    rust_use_scopes(text, &kws, &rust_code_braces(text), &mods.iter().copied().collect::<BTreeSet<_>>())
}

#[test]
fn a_use_in_a_function_body_is_scoped_to_it_and_a_modules_is_not() {
    let text = "use a; fn f() { use b; } mod m { use c; }";
    let got = scopes(text, &[31]).expect("balanced");
    assert_eq!(got, [None, Some(RustUseScope { open: 14, close: 23 }), None]);
}

#[test]
fn a_use_in_macro_braces_is_its_modules() {
    let text = "cfg_if! { if x { use a; } } fn f() { m! { use b; } }";
    let got = scopes(text, &[]).expect("balanced");
    assert_eq!(got[0], None);
    assert_eq!(got[1].map(|s| s.open), Some(35));
}

#[test]
fn braces_that_do_not_pair_say_nothing() {
    assert_eq!(scopes("fn f() { use a;", &[]), None);
    assert_eq!(scopes("} use a;", &[]), None);
}
