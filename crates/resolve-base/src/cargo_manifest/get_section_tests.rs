// codechi:test zut
use super::get_section::get_section;

#[test]
fn a_section_runs_to_the_next_header() {
    let toml = "[package]\nname = \"a\"\n\n[dependencies]\nb = \"1\"\n";
    assert_eq!(get_section(toml, "package").as_deref(), Some("name = \"a\"\n"));
    assert_eq!(get_section(toml, "dependencies").as_deref(), Some("b = \"1\"\n"));
    assert_eq!(get_section(toml, "workspace"), None);
}

#[test]
fn an_array_table_header_ends_no_section() {
    let toml = "[package]\nname = \"a\"\n[[bin]]\nname = \"b\"";
    assert_eq!(get_section(toml, "package").as_deref(), Some("name = \"a\"\n[[bin]]\nname = \"b\""));
}
