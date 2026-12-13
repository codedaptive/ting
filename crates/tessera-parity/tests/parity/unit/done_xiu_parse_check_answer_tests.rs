use super::done_xiu_support::answers;
use crate::done::xiu::parse_check_answer;

fn zut_parse_check_answer() {
    let bad = r#"{"parses":false,"errors":[{"line":1,"col":15,"message":"expected a parameter"}]}"#;
    for (case, good, broken, ok) in [
        ("both as the spec says", r#"{"parses":true}"#, bad, true),
        ("valid content with an empty errors list", r#"{"parses":true,"errors":[]}"#, bad, true),
        ("parses:false on valid content", r#"{"parses":false,"errors":[{"line":1,"col":0,"message":"x"}]}"#, bad, false),
        ("valid content with errors", r#"{"parses":true,"errors":[{"line":1,"col":0,"message":"x"}]}"#, bad, false),
        ("broken content parses", r#"{"parses":true}"#, r#"{"parses":true}"#, false),
        ("broken content with no errors", r#"{"parses":true}"#, r#"{"parses":false,"errors":[]}"#, false),
        ("an error with a string line", r#"{"parses":true}"#, r#"{"parses":false,"errors":[{"line":"1","col":15,"message":"m"}]}"#, false),
        ("an error with no col", r#"{"parses":true}"#, r#"{"parses":false,"errors":[{"line":1,"message":"m"}]}"#, false),
        ("an error with an empty message", r#"{"parses":true}"#, r#"{"parses":false,"errors":[{"line":1,"col":15,"message":""}]}"#, false),
    ] {
        let set = answers(&[], &[("a3", good), ("a3_bad", broken)], &[]);
        assert_eq!(parse_check_answer(&set).is_ok(), ok, "{case}: {:?}", parse_check_answer(&set));
    }
}

case_table! {
    zut_parse_check_answer,
}
