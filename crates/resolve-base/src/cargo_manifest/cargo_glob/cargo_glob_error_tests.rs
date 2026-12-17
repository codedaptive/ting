// codechi:test zut
use super::CargoGlobError;

#[test]
fn cargo_glob_errors_keep_the_units_and_picomatch_throw_reason() {
    let error = CargoGlobError::Throws {
        reason: "Expected a non-empty string".into(),
    };
    assert_eq!(error.clone(), error);
    assert_ne!(error, CargoGlobError::TooLong { units: 65537 });
}
