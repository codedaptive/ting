use super::done_xiu_support::answers;
use crate::done::xiu::inline_check_answer;

fn zut_inline_check_answer() {
    for (case, answer, ok) in [
        ("inlinable", r#"{"inlinable":true,"body":"Circle { radius: 1.0 }","params":[]}"#, true),
        ("not inlinable", r#"{"inlinable":false,"reason":"side-effect-arg"}"#, false),
        ("another body", r#"{"inlinable":true,"body":"Circle { radius: 2.0 }","params":[]}"#, false),
        ("no params", r#"{"inlinable":true,"body":"Circle { radius: 1.0 }"}"#, false),
        ("inlinable missing", r#"{"body":"Circle { radius: 1.0 }","params":[]}"#, false),
    ] {
        let set = answers(&[], &[("c3", answer)], &[]);
        assert_eq!(inline_check_answer(&set).is_ok(), ok, "{case}");
    }
    let refused = answers(&[], &[("c3", r#"{"inlinable":false,"reason":"defer"}"#)], &[]);
    assert_eq!(inline_check_answer(&refused), Err("inlinable: false, reason \"defer\"".to_string()), "the reason is named");
}

case_table! {
    zut_inline_check_answer,
}
