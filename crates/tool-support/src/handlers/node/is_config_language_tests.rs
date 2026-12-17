// codechi:test zut
use ::shared::Language;

use super::is_config_language::is_config_language;

#[test]
fn yaml_and_properties_are_configuration() {
    assert!(is_config_language(Language::Yaml));
    assert!(is_config_language(Language::Properties));
    assert!(!is_config_language(Language::Xml));
    assert!(!is_config_language(Language::Rust));
}
