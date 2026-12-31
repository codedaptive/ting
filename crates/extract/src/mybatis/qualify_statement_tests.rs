// codechi:test zut
use super::qualify_statement;

fn q(namespace: &str, id: &str) -> (String, String) {
    qualify_statement(namespace, id)
}

#[test]
fn a_namespace_prefixes_the_id_whole() {
    assert_eq!(q("com.example.FooMapper", "getById"), ("com.example.FooMapper::getById".into(), "getById".into()));
    assert_eq!(q("Account", "a.b"), ("Account::a.b".into(), "a.b".into()));
}

#[test]
fn without_one_the_id_splits_at_its_last_dot() {
    assert_eq!(q("", "Account.getById"), ("Account::getById".into(), "getById".into()));
    assert_eq!(q("", "a.b.c"), ("a.b::c".into(), "c".into()));
    assert_eq!(q("", "plain"), ("plain".into(), "plain".into()));
}
