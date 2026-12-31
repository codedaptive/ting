// codechi:test zut
use super::test_support::{call, calls};

const CHAINED: &str = "struct S {
  build() {
    Image(x).width(10).onClick(this.f, this.g, that.h)
  }
}
function plain() { svc.save(); go() }
";

// attributes chained on a call result are dotted; every `this.` handler is a call, `that.h` is not; a named
// receiver's call and a bare call take the generic paths.
#[test]
fn zut_a_chain_on_a_call_result_is_dotted_and_other_calls_fall_through() {
    assert_eq!(
        calls(CHAINED),
        [
            call("Image", 3, 4, "build"),
            call(".width", 3, 13, "build"),
            call(".onClick", 3, 23, "build"),
            call("f", 3, 31, "build"),
            call("g", 3, 39, "build"),
            call("svc.save", 6, 19, "plain"),
            call("go", 6, 31, "plain"),
        ]
    );
}

// the innermost call of a chain under a leading dot has a bare callee, which is the first attribute.
#[test]
fn zut_the_innermost_call_under_a_leading_dot_is_an_attribute() {
    assert_eq!(
        calls("@Extend(Text) function fancy() { .fontSize(12).onClick(this.g) }\n"),
        [call(".onClick", 1, 47, "fancy"), call("g", 1, 55, "fancy"), call(".fontSize", 1, 34, "fancy")]
    );
}
