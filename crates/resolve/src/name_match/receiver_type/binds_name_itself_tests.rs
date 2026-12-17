// codechi:test rit
//! A function body's own bindings of a name.

use super::binds_name_itself::binds_name_itself;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn binds(body: &str, name: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a/F.x", body);
    let mut f = node(
        "f",
        NodeKind::Method,
        "f",
        "C::f",
        "a/F.x",
        Language::Swift,
        1,
    );
    f.end_line = body.lines().count() as u32;
    binds_name_itself(&f, name, &ctx)
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_local_a_loop_variable_or_a_lambda_parameter() {
        assert!(binds("func f() {\n    let cache = Other()\n}", "cache"));
        assert!(binds(
            "void f() {\n    foreach (var item in items) {}\n}",
            "item"
        ));
        assert!(binds(
            "void f() {\n    for (Foo item : items) {}\n}",
            "item"
        ));
        assert!(binds("void f() {\n    run(x => x.go());\n}", "x"));
        assert!(binds("void f() {\n    run((a, x) => x.go());\n}", "x"));
        assert!(binds("fun f() {\n    run { x -> x.go() }\n}", "x"));
        assert!(binds("void f() {\n    Try(out Parsed value);\n}", "value"));
    }

    #[test]
    fn zit_pin_regex_once_binding_escapes_names_across_lines() {
        assert!(binds("let xAy; let\n x$y = 1", "x$y"));
        assert!(!binds("let xAy; use(x$y)", "x$y"));
    }

    #[test]
    fn zit_pin_regex_once_binding_ascii_boundary_and_distinct_names() {
        assert!(binds("let cacheX = 0; let cacheé = 1", "cache"));
        assert!(!binds("let cacheX = 0; use(cache)", "cache"));
        assert!(binds("let first = 0; let second = 1", "first"));
        assert!(binds("let first = 0; let second = 1", "second"));
    }

    #[test]
    fn zit_a_use_of_the_name_binds_nothing() {
        assert!(!binds("func f() {\n    _ = cache.get(\"a\")\n}", "cache"));
        assert!(!binds("func f() {\n    let caches = 1\n}", "cache"));
    }
}
