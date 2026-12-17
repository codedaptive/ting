// codechi:test zut
use super::vapor_handler_ref::vapor_handler_ref;
use std::collections::HashMap;

#[test]
fn handler_encoding_keeps_named_and_known_instance_owners() {
    let receivers = HashMap::from([("todos".to_string(), "TodoController".to_string())]);
    for (expr, expected) in [
        ("API.PackageController.get", "API.PackageController@get"),
        ("self.index", "@index"),
        ("Self.index", "@index"),
        ("index", "@index"),
        ("todos.index", "TodoController@index"),
        ("unknown.index", "@index"),
        ("unknown.path.index", "@index"),
    ] {
        assert_eq!(
            vapor_handler_ref(expr, &receivers).as_deref(),
            Some(expected)
        );
    }
    assert_eq!(vapor_handler_ref("", &receivers), None);
}
