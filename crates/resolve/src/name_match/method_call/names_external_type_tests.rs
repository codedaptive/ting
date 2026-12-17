// codechi:test zut
//! Receivers written as type names.

use super::names_external_type::names_external_type;
use ::shared::Language;

#[test]
fn zut_a_capitalized_identifier_by_language() {
    assert!(names_external_type("JSONDecoder", Language::Swift));
    assert!(!names_external_type("decoder", Language::Swift));
    assert!(!names_external_type("A.B", Language::Swift));
    assert!(names_external_type("TStrings", Language::Pascal));
    assert!(names_external_type("Exception", Language::Pascal));
    assert!(!names_external_type("Widget", Language::Pascal));
    assert!(names_external_type("Vec", Language::Rust));
    assert!(!names_external_type("Self", Language::Rust));
    assert!(!names_external_type("REQ_ID", Language::Rust));
    assert!(!names_external_type("Server", Language::Go));
    assert!(!names_external_type("Server", Language::Cpp));
}
