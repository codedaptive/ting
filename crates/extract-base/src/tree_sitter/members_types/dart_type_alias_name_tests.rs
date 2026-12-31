// codechi:test zit
// Fork 4fdda779 languages/dart.ts:46-60: the last type name before `=`, type parameters or parameters.
use super::dart_type_alias_name::dart_type_alias_name;
use super::sibling_test_support::{find, with_syntax};

fn alias_name(source: &str) -> Option<String> {
    let mut name = None;
    with_syntax("dart", source, |root| {
        name = dart_type_alias_name(find(root, "type_alias").unwrap()).map(|n| source[n.byte_range()].to_string());
    });
    name
}

#[test]
fn zut_a_legacy_typedef_is_named_after_its_return_type() {
    assert_eq!(alias_name("typedef Report LegacyMaker(int n);\n").as_deref(), Some("LegacyMaker"));
}

#[test]
fn zut_a_generic_typedef_is_named_before_its_type_parameters() {
    assert_eq!(alias_name("typedef Mapper<T> = T Function(Report r);\n").as_deref(), Some("Mapper"));
}

#[test]
fn zut_a_plain_typedef_is_named_before_the_equals() {
    assert_eq!(alias_name("typedef Reports = List<Report>;\n").as_deref(), Some("Reports"));
}
