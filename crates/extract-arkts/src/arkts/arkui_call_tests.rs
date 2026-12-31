// codechi:test zut
use super::test_support::{call, calls};

// a call that is none of the three DSL shapes takes the generic path, at file scope and in a method alike.
#[test]
fn zut_a_plain_call_takes_the_generic_path() {
    assert_eq!(
        calls("foo()\nstruct S { build() { bar() } }\n"),
        [call("foo", 1, 0, "Index.ets"), call("bar", 2, 21, "build")]
    );
}
