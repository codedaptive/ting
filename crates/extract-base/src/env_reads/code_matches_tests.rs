// codechi:test zut
use super::code_matches::code_matches;
use regex::Regex;

#[test]
fn keeps_only_code() {
    let re = Regex::new("env").ok();
    for (text, mask, expected) in [("//env\nenv", "     \nenv", Some(6)), ("#env", "    ", None)] {
        let found = code_matches(text, mask, &re).next().map(|m| m.start());
        assert_eq!(found, expected, "{text:?}");
    }
}
