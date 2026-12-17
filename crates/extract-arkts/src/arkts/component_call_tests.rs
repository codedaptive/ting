// codechi:test zut
use super::test_support::{call, calls};

const COMPONENT: &str = "struct S {
  build() {
    Column({space: 8}) { Text('a') }.height('100%').onClick(this.tap).onHover(() => {})
  }
}
";

// the component is a plain-named call at the expression's start; each attribute is dotted at its name; the event
// attribute's `this.tap` is a call at the member; an arrow handler adds nothing; the child component is its own call.
#[test]
fn zut_a_component_expression_calls_its_component_attributes_and_handlers() {
    assert_eq!(
        calls(COMPONENT),
        [
            call("Column", 3, 4, "build"),
            call(".height", 3, 37, "build"),
            call(".onClick", 3, 52, "build"),
            call("tap", 3, 60, "build"),
            call(".onHover", 3, 70, "build"),
            call("Text", 3, 25, "build"),
        ]
    );
}
