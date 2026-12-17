// codechi:test rit
//! A Java field's type read from its signature.

use super::java_field_signature_type::java_field_signature_type;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn reads_the_type_before_the_field_name() {
    let rows: [(&str, Option<&str>, Option<&str>); 4] = [
        ("code", Some("CodeBlock.Builder code"), Some("CodeBlock::Builder")),
        ("items", Some("List<Item> items"), Some("List")),
        ("count", Some("int count"), None),
        ("code", None, None),
    ];
    for (name, signature, expected) in rows {
        let mut field = node("f", NodeKind::Field, name, name, "F.java", Language::Java, 1);
        field.signature = signature.map(String::from);
        assert_eq!(java_field_signature_type(&field).as_deref(), expected, "{signature:?}");
    }
}
