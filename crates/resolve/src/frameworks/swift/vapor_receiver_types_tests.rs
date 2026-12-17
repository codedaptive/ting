// codechi:test zut
use super::vapor_receiver_types::vapor_receiver_types;

#[test]
fn zut_regex_once_u1_receiver_boundary_unicode_and_multiline() {
    let receivers = vapor_receiver_types("outlet fake = Wrong() élet good =\n API.Controller()\nvar typed: Named = Other()");
    assert_eq!(receivers.len(), 2);
    assert_eq!(receivers.get("good").map(String::as_str), Some("API.Controller"));
    assert_eq!(receivers.get("typed").map(String::as_str), Some("Named"));
}

#[test]
fn zut_explicit_receiver_types_precede_constructor_types() {
    let receivers = vapor_receiver_types("let todos = TodoController()\nvar users: UserController = API.UserController()\nlet Upper = UpperController()");
    assert_eq!(
        receivers.get("todos").map(String::as_str),
        Some("TodoController")
    );
    assert_eq!(
        receivers.get("users").map(String::as_str),
        Some("UserController")
    );
    assert!(!receivers.contains_key("Upper"));
}
