// codechi:test rit
//! `override_filter` (4fdda779, override-parameters.ts:37-105; the C# rows of
//! __tests__/override-overload-pairing.test.ts:177-240).

use super::override_filter::override_filter;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

const SOURCE: &str = "public interface IStore
{
    object Put(string key);
    object Put(List<string> keys, double count);
    object Put(int index);
}
public class Store : IStore
{
    public object Put(String key) => null;
    public object Put(System.Collections.Generic.List<string> keys, Double count = 1.0) => null;
    public object Put(int index) => null;
    public object Put(List keys, double count) => null;
}
public interface IRepo<T>
{
    void Save(T entity);
}
public class UserRepo : IRepo<string>
{
    public void Save(string entity) { }
    public void Save(string entity, bool flush) { }
    public void Save(int other) { }
}";

/// A one-line declaration in `A.cs`, its id its line.
fn at(kind: NodeKind, name: &str, line: u32, end_line: u32) -> Node {
    Node {
        end_line,
        ..node(
            &line.to_string(),
            kind,
            name,
            name,
            "A.cs",
            Language::Csharp,
            line,
        )
    }
}

#[test]
fn override_filter_keeps_the_overloads_whose_parameters_match() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.cs", SOURCE);
    for (kind, name, line, end) in [
        (NodeKind::Interface, "IStore", 1, 6),
        (NodeKind::Class, "Store", 7, 13),
        (NodeKind::Interface, "IRepo", 14, 17),
        (NodeKind::Class, "UserRepo", 18, 23),
    ] {
        ctx.add_node(at(kind, name, line, end));
    }
    let put = |line| at(NodeKind::Method, "Put", line, line);
    let save = |line| at(NodeKind::Method, "Save", line, line);
    let mut swift = put(30);
    swift.id = "swift".into();
    swift.language = Language::Swift;
    let mut unreadable = put(1);
    unreadable.id = "unreadable".into();
    let jvm = |id: &str, language, signature: Option<&str>| Node {
        id: id.into(),
        language,
        signature: signature.map(Into::into),
        ..put(30)
    };
    let jvm_methods = vec![
        jvm("java1", Language::Java, Some("Object (String key)")),
        jvm(
            "java2",
            Language::Java,
            Some("Object (List<String> keys, double count)"),
        ),
        jvm("kotlin1", Language::Kotlin, Some("(key: String): Any?")),
        jvm(
            "kotlin2",
            Language::Kotlin,
            Some("(keys: List<String>, count: Double = 1.0): Any?"),
        ),
        jvm("scala0", Language::Scala, Some(": Int")),
        jvm(
            "scala2",
            Language::Scala,
            Some("(keys: List[String], count: Double): Any"),
        ),
        jvm("java-unread", Language::Java, None),
    ];
    let rows: [(Node, Vec<Node>, &[&str]); 10] = [
        (put(3), vec![put(9), put(10), put(11), put(12)], &["9"]),
        (put(4), vec![put(9), put(10), put(11), put(12)], &["10"]),
        (put(4), vec![put(11), put(12)], &["12"]),
        (put(5), vec![put(9), put(10), put(11), put(12)], &["11"]),
        (
            put(3),
            vec![put(11), swift.clone(), unreadable.clone()],
            &["swift", "unreadable"],
        ),
        (save(16), vec![save(20), save(21), save(22)], &["20", "22"]),
        (unreadable.clone(), vec![put(9), put(11)], &["9", "11"]),
        (
            Node {
                language: Language::Swift,
                ..put(3)
            },
            vec![put(9), put(11)],
            &["9", "11"],
        ),
        (
            Node {
                language: Language::Java,
                ..put(3)
            },
            vec![put(9), put(11)],
            &["9", "11"],
        ),
        (
            put(4),
            jvm_methods,
            &["java2", "kotlin2", "scala2", "java-unread"],
        ),
    ];
    for (base, methods, expected) in rows {
        let methods: Vec<&Node> = methods.iter().collect();
        let kept: Vec<&str> = override_filter(&base, &methods, &ctx)
            .iter()
            .map(|m| m.id.as_str())
            .collect();
        assert_eq!(kept, expected, "base {} {:?}", base.id, base.language);
    }
}
