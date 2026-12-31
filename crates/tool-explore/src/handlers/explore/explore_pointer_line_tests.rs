// codechi:test zit
use super::{explore_pointer_line::explore_pointer_line, explore_test_fixture::file};
#[test]
fn a_pointer_names_the_file_symbol_and_line_without_a_source_fence() {
    assert_eq!(explore_pointer_line(&file()), "- src/a.ts: alphaFlow:1");
}
