// codechi:test zut
use super::import_group::import_group;
use regex::Regex;

#[test]
fn import_alternatives() {
    let re = Regex::new(r"(env)|(var)|other").unwrap();
    for (text, expected) in [("env", Some("env")), ("var", Some("var")), ("other", None)] {
        let captures = re.captures(text).unwrap();
        assert_eq!(import_group(&captures).map(|m| m.as_str()), expected);
    }
}
