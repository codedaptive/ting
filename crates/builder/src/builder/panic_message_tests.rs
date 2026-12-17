// codechi:test zut
use std::any::Any;

use super::panic_message::panic_message;

#[test]
fn panic_message_answers_the_text_a_panic_carried() {
    let rows: [(&str, Box<dyn Any + Send>, &str); 3] = [
        ("a &str payload", Box::new("the index is gone"), "the index is gone"),
        ("a String payload", Box::new(String::from("row 7 is bad")), "row 7 is bad"),
        ("any other payload", Box::new(42_u32), "a panic with no message"),
    ];
    for (case, payload, expected) in rows {
        assert_eq!(panic_message(payload.as_ref()), expected, "{case}");
    }
}
