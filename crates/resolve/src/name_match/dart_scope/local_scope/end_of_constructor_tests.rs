// codechi:test zit
//! `end_of_constructor` finds where an initializer list and body end.

use super::end_of_constructor::end_of_constructor;
use super::match_brackets::match_brackets;

fn end_after_colon(code: &str) -> usize {
    let bytes = code.as_bytes();
    let colon = code.find(':').unwrap();
    end_of_constructor(bytes, &match_brackets(bytes), colon + 1)
}

// Fork dart-local-scope.ts:238-241: a `{}` value after `=` is skipped; the body after a word closes it all.
#[test]
fn zit_body_after_initializers_ends_it() {
    let code = "Foo(this.x) : _m = {}, y = 1 { body; }";
    assert_eq!(end_after_colon(code), 37);
}

// Fork dart-local-scope.ts:231-232: no body: the `;` after the initializers.
#[test]
fn zit_semicolon_ends_a_bodiless_constructor() {
    let code = "Foo(int x) : assert(x > 0);";
    assert_eq!(end_after_colon(code), 26);
}
