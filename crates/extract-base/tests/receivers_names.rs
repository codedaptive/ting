//! Sibling tests for `receiver_call_name` (f2b04c92 tree-sitter.ts:6131-6432, the member-call receiver ladder) on
//! each language's native parse.

#[path = "names/syntax.rs"]
mod syntax;
#[path = "support/parse.rs"]
mod parse;
#[path = "support/lookup.rs"]
mod lookup;
use parse::with_syntax;
use lookup::find_text;
use shared_model::Language;
use syntax::name_of;
#[test]
fn receiver_chains_use_the_language_rules() {
    for (grammar, language, kind, source, call, expected) in [
        (
            "rust",
            Language::Rust,
            "call_expression",
            "fn f(){self.services.store.put();}",
            "self.services.store.put()",
            "self.services.store.put",
        ),
        (
            "rust",
            Language::Rust,
            "call_expression",
            "fn f(){x.foo().bar();}",
            "x.foo().bar()",
            "x.foo().bar",
        ),
        (
            "rust",
            Language::Rust,
            "call_expression",
            "fn f(){Foo::new().bar();}",
            "Foo::new().bar()",
            "Foo::new().bar",
        ),
        ("rust", Language::Rust, "call_expression", "fn f(){(a).b();}", "(a).b()", "b"),
        (
            "go",
            Language::Go,
            "call_expression",
            "package x\nfunc f(){target.conn.Exec()}",
            "target.conn.Exec()",
            "target.conn.Exec",
        ),
        (
            "go",
            Language::Go,
            "call_expression",
            "package x\nfunc f(){a.b.c.D()}",
            "a.b.c.D()",
            "D",
        ),
        (
            "kotlin",
            Language::Kotlin,
            "call_expression",
            "fun f(){a?.b?.c()}",
            "a?.b?.c()",
            "a.b.c",
        ),
        (
            "kotlin",
            Language::Kotlin,
            "call_expression",
            "fun f(){a.b.c.d.e.f()}",
            "a.b.c.d.e.f()",
            "f",
        ),
        (
            "swift",
            Language::Swift,
            "call_expression",
            "func f(){API.Controller.query()}",
            "API.Controller.query()",
            "API.Controller.query",
        ),
        (
            "swift",
            Language::Swift,
            "call_expression",
            "func f(){Self.A.b()}",
            "Self.A.b()",
            "b",
        ),
        (
            "python",
            Language::Python,
            "call",
            "d.setdefault(k, []).append(v)",
            "d.setdefault(k, []).append(v)",
            "d.setdefault().append",
        ),
        ("python", Language::Python, "call", "arr[0]().run()", "arr[0]().run()", ""),
        (
            "cpp",
            Language::Cpp,
            "call_expression",
            "void f(){mgr.view().render();}",
            "mgr.view().render()",
            "mgr.view().render",
        ),
        (
            "typescript",
            Language::Typescript,
            "call_expression",
            "class A{m(){this.mailer.send();}}",
            "this.mailer.send()",
            "this.mailer.send",
        ),
    ] {
        assert_eq!(name_of(grammar, language, source, kind, call), expected, "{source}");
    }
}

#[test]
fn rust_receiver_limits_count_links_after_dropping_turbofish() {
    for n in [16, 17] {
        let chain = format!("r{}", ".a".repeat(n));
        let call = format!("{chain}.m()");
        let source = format!("fn f() {{ {call}; }}");
        let expected = if n == 16 { format!("{chain}.m") } else { "m".into() };
        assert_eq!(name_of("rust", Language::Rust, &source, "call_expression", &call), expected);
    }

    use extract_base::tree_sitter::strip_rust_turbofish;
    assert_eq!(strip_rust_turbofish("a::<Vec<u8>>::b::<fn() -> u8>"), "a::b");
    assert_eq!(strip_rust_turbofish("Vec<u8>"), "Vec<u8>");
}

#[test]
fn word_names_use_ascii_identifier_rules() {
    use extract_base::tree_sitter::is_word_name;
    for (name, valid) in [
        ("a0", true),
        ("_", true),
        ("0a", false),
        ("a.b", false),
        ("é", false),
        ("", false),
    ] {
        assert_eq!(is_word_name(name), valid, "{name}");
    }
}
