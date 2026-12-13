//! `strip_jsonc`: comments and trailing commas go, strings stay intact.

use resolve_base_jsonc::strip_jsonc;

fn parse(src: &str) -> serde_json::Value {
    serde_json::from_str(&strip_jsonc(src)).unwrap()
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
