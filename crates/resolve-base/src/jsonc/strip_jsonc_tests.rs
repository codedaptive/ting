// codechi:test zit
//! `strip_jsonc`: comments and trailing commas go, strings stay intact.

use super::strip_jsonc::strip_jsonc;

fn parse(src: &str) -> serde_json::Value {
    serde_json::from_str(&strip_jsonc(src)).unwrap()
}

#[test]
fn line_and_block_comments_are_removed() {
    let v = parse("{ // note\n \"a\": 1, /* two\nlines */ \"b\": 2 }");
    assert_eq!((v["a"].as_i64(), v["b"].as_i64()), (Some(1), Some(2)));
}

#[test]
fn trailing_commas_are_removed() {
    let v = parse("{ \"a\": [1, 2,], \"b\": { \"c\": 3, }, }");
    assert_eq!(v["a"].as_array().unwrap().len(), 2);
    assert_eq!(v["b"]["c"], 3);
}

#[test]
fn a_url_in_a_string_survives() {
    assert_eq!(
        parse("{ \"baseUrl\": \"https://cdn.example.com/x\" }")["baseUrl"],
        "https://cdn.example.com/x"
    );
    assert_eq!(
        parse("{ \"a\": \"/* not a comment */ // nor this\" }")["a"],
        "/* not a comment */ // nor this"
    );
}

#[test]
fn an_escaped_quote_does_not_end_the_string() {
    assert_eq!(
        parse("{ \"a\": \"say \\\"//hi\\\"\" }")["a"],
        "say \"//hi\""
    );
}

#[test]
fn an_unterminated_block_comment_swallows_the_rest() {
    assert_eq!(strip_jsonc("{ \"a\": 1 } /* open"), "{ \"a\": 1 } ");
}
