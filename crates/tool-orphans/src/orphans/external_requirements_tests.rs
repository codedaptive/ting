// codechi:test zut
use crate::orphans::external_requirements;

#[test]
fn recognizes_only_listed_language_and_type_pairs() {
    assert_eq!(external_requirements("swift", "Codable"), Some(&["encode", "init"][..]));
    assert_eq!(external_requirements("rust", "Display"), Some(&["fmt"][..]));
    assert_eq!(external_requirements("swift", "Error"), Some(&[][..]));
    assert_eq!(external_requirements("rust", "constructor"), None);
    assert_eq!(external_requirements("rust", "toString"), None);
    assert_eq!(external_requirements("typescript", "Display"), None);
}
