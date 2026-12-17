// codechi:test zut
use super::test_support::{call, calls};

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
fn zut_a_detached_chain_is_dotted_with_its_handlers_from_the_next_statement() {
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
