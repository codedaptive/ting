// codechi:test zut
use super::grep_error::GrepError;

#[test]
fn every_error_displays_its_message_without_a_prefix() {
    for error in [
        GrepError::Pattern("p".into()),
        GrepError::Scope("s".into()),
        GrepError::Failed("f".into()),
    ] {
        let expected = match &error {
            GrepError::Pattern(s) | GrepError::Scope(s) | GrepError::Failed(s) => s,
        };
        assert_eq!(error.to_string(), *expected);
    }
}
