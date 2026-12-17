// codechi:test rit
use super::is_js_locally_bound::is_js_locally_bound;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

/// Fork name-matcher.ts:14085-14171: a file binds a name by a declaration, a `function`/`class`, a parameter or a bare
/// arrow head; an import's `require(`/`import(` value, a string, a member write, an argument and a plain use do not.
#[test]
fn zut_is_js_locally_bound_reads_bindings() {
    let rows: [(&str, &str, bool); 22] = [
        ("x", "const x = 1;\nx();", true),
        ("x", "let x;\nx();", true),
        ("x", "var x = f();\nx();", true),
        ("x", "function x() {}\nx();", true),
        ("x", "class x {}\nx();", true),
        ("x", "const { a, x } = obj;\nx();", true),
        ("x", "function f(a, x) {}\nx();", true),
        ("x", "const g = (a: Map<K, V>, x: number) => x;\nx();", true),
        ("x", "class C {\n  constructor(private readonly x: X) {}\n}\nx();", true),
        ("x", "items.map(x => 1);\nx();", true),
        ("resolve", "new Promise((resolve, reject) => {\n  resolve(1);\n});", true),
        ("reject", "new Promise((resolve, reject) => {\n  reject(1);\n});", true),
        ("x", "new Promise((resolve, reject) => {\n  x(1);\n});", false),
        ("fn", "const fn = utils.compileETag(true); fn('x');", true),
        ("x", "const fn = utils.compileETag(true); fn('x');", false),
        ("x", "const x = require('./m');\nx();", false),
        ("x", "const { x } = await import('./m');\nx();", false),
        ("x", "log('use x here');\nx();", false),
        ("x", "obj.x = 1;\nx();", false),
        ("x", "foo(x);\nx();", false),
        ("x", "x(1);\nx(2);", false),
        ("x", "const xy = 1; const ax = 2;\nx();", false),
    ];
    for (name, source, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file("main.ts", source);
        assert_eq!(is_js_locally_bound(name, "main.ts", &ctx, &ExactNameMemo::default()), expected, "{name}: {source}");
    }
}

/// Fork name-matcher.ts:14086-14099 (`LOCAL_BINDING_MEMO`): the answer is kept per file and name, and a kept answer is
/// returned without searching the file again.
#[test]
fn zut_is_js_locally_bound_answers_from_its_memo() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.ts", "const x = 1;\nx();");
    let memo = ExactNameMemo::default();
    assert!(is_js_locally_bound("x", "main.ts", &ctx, &memo));
    assert_eq!(memo.local_bindings.lock().unwrap().get(&("main.ts".to_owned(), "x".to_owned())), Some(&true));
    memo.local_bindings.lock().unwrap().insert(("main.ts".to_owned(), "y".to_owned()), true);
    assert!(is_js_locally_bound("y", "main.ts", &ctx, &memo), "a kept answer is returned as kept");
}
