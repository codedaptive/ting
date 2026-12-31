// codechi:test zut
//! `Severity` text forms.

use super::Severity;

#[test]
fn error_and_warning_round_trip() {
    assert_eq!("error".parse::<Severity>(), Ok(Severity::Error));
    assert_eq!(Severity::Warning.as_str(), "warning");
    assert!("fatal".parse::<Severity>().is_err());
}
