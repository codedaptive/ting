// codechi:test zut
use super::parse_package_name::parse_package_name;

#[test]
fn the_package_name_is_read_from_its_section() {
    let toml = "[package]\ncategories = [\"x\"]\nname = 'axum-core'\n[lib]\nname = \"other\"";
    assert_eq!(parse_package_name(toml).as_deref(), Some("axum-core"));
    assert_eq!(parse_package_name("[workspace]\nmembers = []\n"), None);
    assert_eq!(parse_package_name("[package]\nversion = \"1\"\n"), None);
}
