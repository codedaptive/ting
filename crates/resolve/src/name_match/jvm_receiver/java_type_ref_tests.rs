// codechi:test rit
//! A Java type written in a file, as the project type it names.

use super::java_type_ref::java_type_ref;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn a_written_package_or_an_import_pins_the_declaration() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.java", "import com.x.Rule;\nimport com.k.Svc;\nclass A {}\n");
    ctx.add_file("B.java", "import com.google.Message;\nclass B {}\n");
    for (id, name, qualified, path, language) in [
        ("message", "Message", "org.app::Message", "src/org/app/Message.java", Language::Java),
        ("other-message", "Message", "lib::Message", "lib/Message.java", Language::Java),
        ("rule", "Rule", "com.x::Rule", "src/com/x/Rule.java", Language::Java),
        ("entry", "Entry", "com.x::Rule::Entry", "src/com/x/Rule.java", Language::Java),
        ("svc", "Svc", "Svc", "src/com/k/Svc.kt", Language::Kotlin),
    ] {
        ctx.add_node(node(id, NodeKind::Class, name, qualified, path, language, 1));
    }
    let rows: [(&str, &str, Option<&str>); 10] = [
        ("VH", "A.java", Some("VH")),
        ("Unknown", "A.java", None),
        ("org.app.Message", "A.java", Some("Message")),
        ("other.Message", "A.java", None),
        ("Rule", "A.java", Some("Rule")),
        ("Rule::Entry", "A.java", Some("Rule::Entry")),
        ("Rule::Missing", "A.java", None),
        ("Svc", "A.java", Some("Svc")),
        ("Message", "B.java", None),
        ("Message", "A.java", Some("Message")),
    ];
    for (written, file, expected) in rows {
        assert_eq!(java_type_ref(written, file, &ctx).as_deref(), expected, "{written} in {file}");
    }
}
