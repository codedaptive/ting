// codechi:test zut
use super::project_path_property::project_path_property;

#[test]
fn is_a_string_saying_it_is_required() {
    let property = project_path_property();
    assert_eq!(property["type"], "string");
    let description = property["description"].as_str().unwrap();
    assert!(description.starts_with("REQUIRED: the root path of the code to query"));
    assert!(description.ends_with("at the directory the session was launched in."));
}
