// codechi:test zut
use super::UnbuiltDirectory;

#[test]
fn an_unbuilt_directory_omits_an_absent_unsafe_reason() {
    let note = UnbuiltDirectory { root: "/p".into(), unsafe_reason: None };
    let wire = serde_json::json!({"root": "/p"});
    assert_eq!(serde_json::to_value(&note).unwrap(), wire);
    assert_eq!(serde_json::from_value::<UnbuiltDirectory>(wire).unwrap(), note);
}

#[test]
fn an_unbuilt_directory_keeps_a_free_text_unsafe_reason() {
    let note = UnbuiltDirectory { root: "/p".into(), unsafe_reason: Some("your home directory".into()) };
    let wire = serde_json::json!({"root": "/p", "unsafe": "your home directory"});
    assert_eq!(serde_json::to_value(&note).unwrap(), wire);
    assert_eq!(serde_json::from_value::<UnbuiltDirectory>(wire).unwrap(), note);
}
