// codechi:test zut
//! A Java type expression spelled for lookup.

use super::jvm_type_name::jvm_type_name;

#[test]
fn spells_the_package_and_class_chain_and_rejects_non_types() {
    let rows: [(&str, Option<&str>); 11] = [
        ("Foo", Some("Foo")),
        ("java.util.List<Foo>", Some("java.util.List")),
        ("Map.Entry<K, V>", Some("Map::Entry")),
        ("org.app.Message", Some("org.app.Message")),
        ("Map<String, List<Integer>>", Some("Map")),
        ("String[]", Some("String")),
        ("Object...", Some("Object")),
        ("pkg.Outer.Inner", Some("pkg.Outer::Inner")),
        ("int", None),
        ("this", None),
        ("None", None),
    ];
    for (raw, expected) in rows {
        assert_eq!(jvm_type_name(raw).as_deref(), expected, "{raw}");
    }
}
