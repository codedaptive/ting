// codechi:test rit
//! `signature_parameter_count` (4fdda779, override-parameters.ts:158-187, :255-276, :319-338, :377-390).

use super::signature_parameter_count::signature_parameter_count;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

#[test]
fn signature_parameter_count_counts_the_declared_parameters() {
    let rows: [(Language, Option<&str>, Option<usize>); 22] = [
        (Language::Java, Some("Object (String key)"), Some(1)),
        (
            Language::Java,
            Some(" Object (List<String> keys, double count) "),
            Some(2),
        ),
        (Language::Java, Some("void ()"), Some(0)),
        (Language::Java, Some("void (Foo this, int x)"), Some(1)),
        (
            Language::Java,
            Some("void (final String... parts, int data [ ])"),
            Some(2),
        ),
        (
            Language::Java,
            Some("void (@Named(\"a, b\") String id, @a.b.C int n)"),
            Some(2),
        ),
        (Language::Java, Some("void (@Nullable x)"), None),
        (Language::Java, Some("void (String)"), None),
        (
            Language::Java,
            Some("Object (String key) throws IOException"),
            None,
        ),
        (Language::Java, Some("void (String key"), None),
        (Language::Java, Some("  "), None),
        (Language::Java, None, None),
        (Language::Kotlin, Some("(key: String): Any?"), Some(1)),
        (
            Language::Kotlin,
            Some("(vararg keys: String, count: Double = 1.0): Unit"),
            Some(2),
        ),
        (
            Language::Kotlin,
            Some("(@param:JsonProperty(\"x\") name: String)"),
            Some(1),
        ),
        (
            Language::Kotlin,
            Some("(f: (Int, Int) -> Unit, g: Map<String, Int>): Unit"),
            Some(2),
        ),
        (Language::Kotlin, Some("(name): Unit"), None),
        (Language::Kotlin, Some(": Int"), None),
        (Language::Scala, Some(": Int"), Some(0)),
        (
            Language::Scala,
            Some("(keys: List[String], count: Double): Any"),
            Some(2),
        ),
        (Language::Scala, Some("(f: => Unit, x: = 1): Unit"), None),
        (Language::Csharp, Some("Object (String key)"), None),
    ];
    for (language, signature, expected) in rows {
        let method = Node {
            signature: signature.map(Into::into),
            ..node("m", NodeKind::Method, "put", "put", "A", language, 1)
        };
        assert_eq!(
            signature_parameter_count(&method),
            expected,
            "{language:?} {signature:?}"
        );
    }
}
