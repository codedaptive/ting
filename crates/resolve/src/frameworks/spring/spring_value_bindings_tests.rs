// codechi:test rit
use super::spring_value_bindings::spring_value_bindings;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, Node, ReferenceKind};

/// The bindings of comment-free `src` (the blanked text is the text itself).
fn bindings(file: &str, src: &str, lang: Language) -> (Vec<Node>, Vec<UnresolvedRef>) {
    let (mut nodes, mut refs) = (Vec::new(), Vec::new());
    spring_value_bindings(file, src, src, lang, &mut nodes, &mut refs, 0);
    (nodes, refs)
}

// Fork java.ts:458,461-462,490-493: a key that is empty after trimming, or missing, binds nothing.
#[test]
fn zut_empty_keys_bind_nothing() {
    let (nodes, refs) = bindings("A.java", "@Value(\"${ }\") int a;\n@Value(\"${:x}\") int b;\n@ConfigurationProperties(prefix = \"\")", Language::Java);
    assert!(nodes.is_empty());
    assert!(refs.is_empty());
}

// Fork java.ts:458-521: every `@Value` before every `@ConfigurationProperties`, whatever the text order.
#[test]
fn zut_value_bindings_come_before_configuration_properties() {
    let src = "@ConfigurationProperties(\"app\")\nclass P {}\n@Value('${ db.url :x}') String url;";
    let (nodes, refs) = bindings("P.java", src, Language::Java);
    assert_eq!(nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["spring-value:P.java:3:db.url", "spring-cp:P.java:1:app"]);
    assert_eq!(nodes.iter().map(|n| n.qualified_name.as_str()).collect::<Vec<_>>(), ["P.java::@Value:db.url", "P.java::@ConfigurationProperties:app"]);
    assert_eq!(nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["db.url", "app"]);
    assert_eq!(refs.iter().map(|r| (r.from_node_id.as_str(), r.reference_name.as_str())).collect::<Vec<_>>(), [("spring-value:P.java:3:db.url", "db.url"), ("spring-cp:P.java:1:app", "app:prefix")]);
}

// Fork java.ts:464-477,479-487: one line, columns 0 to the match's length; the reference sits at the node.
#[test]
fn zut_binding_node_spans_the_match_and_reference_sits_on_it() {
    let (nodes, refs) = bindings("A.kt", "\n@Value(\"${a.b}\") val x = 1", Language::Kotlin);
    let n = &nodes[0];
    assert_eq!((n.start_line, n.end_line, n.start_column, n.end_column, n.language), (2, 2, 0, 16, Language::Kotlin));
    assert_eq!(n.signature.as_deref(), Some("@Value(\"a.b\")"));
    let r = &refs[0];
    assert_eq!((r.reference_kind, r.line, r.column, r.language, r.file_path.as_str()), (ReferenceKind::Edge(EdgeKind::References), 2, 0, Language::Kotlin, "A.kt"));
}
