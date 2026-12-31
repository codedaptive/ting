// codechi:test rit
//! A JVM receiver's type read from its local or parameter declaration in the function around the call.

use super::jvm_local_receiver_type::jvm_local_receiver_type;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

/// `source` in one file whose functions start at `functions`; the type `receiver` has on line `line`.
fn infer(language: Language, source: &str, functions: &[u32], receiver: &str, line: u32) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("F", source);
    for (i, start) in functions.iter().enumerate() {
        let mut f = node(&format!("f{i}"), NodeKind::Method, "f", "C::f", "F", language, *start);
        f.end_line = start + 4;
        ctx.add_node(f);
    }
    let r = uref("f0", &format!("{receiver}.m"), EdgeKind::Calls.into(), "F", language, line);
    jvm_local_receiver_type(receiver, &r, &ctx)
}

#[test]
fn reads_the_nearest_declaration_in_scope_by_language() {
    let java = "void a() {\n Other s = null;\n}\nvoid b(org.app.Message s, int n) {\n Map.Entry<K, V> e = it();\n for (final Item it : items) {\n  Box b = new Fresh();\n  s.m(); e.m(); it.m(); b.m(); n.m();\n";
    let kotlin = "fun a() {\n val s: Other = x\n}\nfun b(p: Repo) {\n val s = Builder(1)\n s.m(); p.m()\n";
    let scala = "def a() = {\n val s: Other = x\n}\ndef b(p: Setup) = {\n val s = new Runner\n val n = None\n s.m(); p.m(); n.m()\n";
    let rows: [(Language, &str, &str, u32, Option<&str>); 13] = [
        (Language::Java, java, "s", 8, Some("org.app.Message")),
        (Language::Java, java, "e", 8, Some("Map::Entry")),
        (Language::Java, java, "it", 8, Some("Item")),
        (Language::Java, java, "b", 8, Some("Fresh")),
        (Language::Java, java, "n", 8, None),
        (Language::Java, java, "s", 2, Some("Other")),
        (Language::Kotlin, kotlin, "s", 6, Some("Builder")),
        (Language::Kotlin, kotlin, "p", 6, Some("Repo")),
        (Language::Scala, scala, "s", 7, Some("Runner")),
        (Language::Scala, scala, "p", 7, Some("Setup")),
        (Language::Scala, scala, "n", 7, None),
        (Language::Swift, kotlin, "p", 6, None),
        (Language::Kotlin, kotlin, "q", 6, None),
    ];
    for (language, source, receiver, line, expected) in rows {
        let got = infer(language, source, &[1, 4], receiver, line);
        assert_eq!(got.as_deref(), expected, "{language:?} {receiver}@{line}");
    }
}

#[test]
fn a_same_named_variable_of_a_function_above_is_not_read() {
    let java = "void a() {\n Other s = null;\n}\nvoid b() {\n s.m();\n}\n";
    assert_eq!(infer(Language::Java, java, &[1, 4], "s", 5), None);
    assert_eq!(infer(Language::Java, java, &[], "s", 5).as_deref(), Some("Other"));
}
