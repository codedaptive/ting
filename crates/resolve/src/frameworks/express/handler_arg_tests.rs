// codechi:test zut
use super::handler_arg::handler_arg;

// Fork express.ts:530-531: trailing options objects are dropped, but never the last argument left.
#[test]
fn zut_trailing_options_objects_are_not_the_handler() {
    assert_eq!(handler_arg(" auth, ctrl.list, { cache: true }, {}"), Some((6, " ctrl.list")));
    assert_eq!(handler_arg(" { handler }"), Some((0, " { handler }")));
}

// Fork express.ts:530: blank arguments are skipped.
#[test]
fn zut_blank_arguments_are_skipped() {
    assert_eq!(handler_arg(" h, "), Some((0, " h")));
    assert_eq!(handler_arg("  "), None);
}

// Fork express.ts:533-539: a trailing array stands for its last element, offset into the argument text.
#[test]
fn zut_array_stands_for_its_last_element() {
    assert_eq!(handler_arg(" auth, [validate, ctrl.create, ]"), Some((17, " ctrl.create")));
}

// Fork express.ts:536-538: an empty or unclosed array is dropped and the argument before it is the handler.
#[test]
fn zut_empty_or_unclosed_array_falls_back_to_the_previous_argument() {
    assert_eq!(handler_arg(" auth, []"), Some((0, " auth")));
    assert_eq!(handler_arg(" auth, [ctrl.save"), Some((0, " auth")));
    assert_eq!(handler_arg(" []"), None);
}
