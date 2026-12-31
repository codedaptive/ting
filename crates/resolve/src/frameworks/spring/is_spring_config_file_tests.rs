// codechi:test zut
use super::is_spring_config_file::is_spring_config_file;

// Fork java.ts:333-340.
#[test]
fn zut_config_basenames_accept_profiles_and_case_insensitively_match_extensions() {
    for file in ["application.yml", "src/main/resources/application-mysql.properties", "BOOTSTRAP-dev.YAML"] {
        assert!(is_spring_config_file(file), "{file}");
    }
    for file in ["config.yml", "application.yml.bak", "application-.yml", "application.xml"] {
        assert!(!is_spring_config_file(file), "{file}");
    }
}
