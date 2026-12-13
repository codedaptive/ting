use crate::*;

const COMPONENT: &str = "struct S {
  build() {
    Column({space: 8}) { Text('a') }.height('100%').onClick(this.tap).onHover(() => {})
  }
}
";

// the component is a plain-named call at the expression's start; each attribute is dotted at its name; the event
// attribute's `this.tap` is a call at the member; an arrow handler adds nothing; the child component is its own call.
#[test]
fn a_component_expression_calls_its_component_attributes_and_handlers() {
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
fn a_chain_on_a_call_result_is_dotted_and_other_calls_fall_through() {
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
fn the_innermost_call_under_a_leading_dot_is_an_attribute() {
    assert_eq!(
        calls("@Extend(Text) function fancy() { .fontSize(12).onClick(this.g) }\n"),
        [call(".onClick", 1, 47, "fancy"), call("g", 1, 55, "fancy"), call(".fontSize", 1, 34, "fancy")]
    );
}

const DETACHED: &str = "struct S {
  build() {
    Column() {
      Row() {
      }
      .onClick(this.h)
      .width(5)
    }
  }
}
";

// a chain starting on the line after a nested component's `}` is dotted at each detached name, and the event
// attribute's handler comes from the next statement's parentheses.
#[test]
fn a_detached_chain_is_dotted_with_its_handlers_from_the_next_statement() {
    assert_eq!(
        calls(DETACHED),
        [
            call("Column", 3, 4, "build"),
            call("Row", 4, 6, "build"),
            call(".onClick", 6, 7, "build"),
            call("h", 6, 15, "build"),
            call(".width", 7, 7, "build"),
        ]
    );
}

// only `on` followed by a capital is an event attribute: `onclick` and `on` alone bind no handler.
#[test]
fn only_on_and_a_capital_binds_handlers() {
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

// a call that is none of the three DSL shapes takes the generic path, at file scope and in a method alike.
#[test]
fn a_plain_call_takes_the_generic_path() {
    assert_eq!(
        calls("foo()\nstruct S { build() { bar() } }\n"),
        [call("foo", 1, 0, "Index.ets"), call("bar", 2, 21, "build")]
    );
}
