// codechi:test zut
use super::default_exported_name::default_exported_name;

// 4fdda779 frameworks/react.ts:622-636.

fn name(source: &str) -> Option<String> {
    default_exported_name(source)
}

#[test]
fn bare_binding() {
    assert_eq!(name("export default Login;").as_deref(), Some("Login"));
    assert_eq!(name("export default Login\nfoo()").as_deref(), Some("Login"));
}

#[test]
fn declared_function_or_class() {
    assert_eq!(name("export default function Login() {}").as_deref(), Some("Login"));
    assert_eq!(name("export default async function* Gen() {}").as_deref(), Some("Gen"));
    assert_eq!(name("export default class Login {}").as_deref(), Some("Login"));
}

#[test]
fn binding_under_a_type_assertion() {
    assert_eq!(name("export default Login as FC;").as_deref(), Some("Login"));
}

#[test]
fn wrapper_call_hands_its_component() {
    assert_eq!(name("export default observer(Login);").as_deref(), Some("Login"));
    assert_eq!(name("export default connect(mapState)(Login);").as_deref(), Some("Login"));
}

#[test]
fn object_or_no_default_export_names_nothing() {
    assert_eq!(name("export default { a: 1 };"), None);
    assert_eq!(name("export const a = 1;"), None);
}
