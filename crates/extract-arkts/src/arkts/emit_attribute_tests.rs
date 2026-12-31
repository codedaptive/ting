// codechi:test zut
use super::test_support::{call, calls};

// only `on` followed by a capital is an event attribute: `onclick` and `on` alone bind no handler.
#[test]
fn zut_only_on_and_a_capital_binds_handlers() {
    let source = "struct S {\n  build() {\n    Image(x).onclick(this.a).on(this.b).onTap(this.c)\n  }\n}\n";
    assert_eq!(
        calls(source),
        [
            call("Image", 3, 4, "build"),
            call(".onclick", 3, 13, "build"),
            call(".on", 3, 29, "build"),
            call(".onTap", 3, 40, "build"),
            call("c", 3, 46, "build"),
        ]
    );
}
