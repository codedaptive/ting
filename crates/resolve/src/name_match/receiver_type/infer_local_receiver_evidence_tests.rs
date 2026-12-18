// codechi:test rit
//! Shared inference keeps both type and declaration-line evidence within the function's scan window.

use super::infer_local_receiver_evidence::infer_local_receiver_evidence;
use crate::test_support::rust_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_evidence_keeps_the_nearest_matching_line_and_its_first_pattern() {
    let source =
        "fn caller(pool: &Old) {\n    let pool: Other = Pool::new();\n    pool.len();\n}\n";
    let ctx = rust_project(&[("src/lib.rs", source)]);
    let r = uref(
        "caller",
        "pool.len",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        3,
    );
    assert_eq!(
        infer_local_receiver_evidence("pool", &r, &ctx),
        Some(("Pool".into(), 2))
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_evidence_does_not_cross_the_enclosing_function() {
    let source = "fn first() { let pool= Pool::new(); }\nfn caller() {\n    pool.len();\n}\n";
    let ctx = rust_project(&[("src/lib.rs", source)]);
    let r = uref(
        "caller",
        "pool.len",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        3,
    );
    assert_eq!(infer_local_receiver_evidence("pool", &r, &ctx), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_evidence_skips_generated_lines_above_the_shared_bound() {
    let source = format!(
        "fn caller(pool: &Old) {{\n    let pool= Pool::new();{}\n    pool.len();\n}}\n",
        " ".repeat(10_000)
    );
    let ctx = rust_project(&[("src/lib.rs", &source)]);
    let r = uref(
        "caller",
        "pool.len",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        3,
    );
    assert_eq!(
        infer_local_receiver_evidence("pool", &r, &ctx),
        Some(("Old".into(), 1))
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_shared_line_bound_counts_original_utf16_units_not_utf8_bytes() {
    // Fork name-matcher.ts:20901 bounds the original JavaScript string's length, in UTF-16 units.
    for (padding, expected) in [
        ("\u{042f}".repeat(6_000), ("Pool", 2)),
        ("\u{1f980}".repeat(6_000), ("Old", 1)),
    ] {
        let source = format!("fn caller(pool: &Old) {{\n    let pool= Pool::new(); // {padding}\n    pool.len();\n}}\n");
        let ctx = rust_project(&[("src/lib.rs", &source)]);
        let r = uref(
            "caller",
            "pool.len",
            EdgeKind::Calls.into(),
            "src/lib.rs",
            Language::Rust,
            3,
        );
        assert_eq!(
            infer_local_receiver_evidence("pool", &r, &ctx),
            Some((expected.0.into(), expected.1))
        );
    }
}

fn python_evidence(source: &str, receiver: &str, line: u32, scope_start: u32) -> Option<(String, usize)> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.py", source);
    let mut function = node("caller", NodeKind::Function, "run", "run", "use.py", Language::Python, scope_start);
    function.end_line = line;
    ctx.add_node(function);
    let r = uref("caller", &format!("{receiver}.go"), EdgeKind::Calls.into(), "use.py", Language::Python, line);
    infer_local_receiver_evidence(receiver, &r, &ctx)
}

// Fork name-matcher.ts:22790: indented constructor statements are bindings.
#[test]
fn zut_python_evidence_indented_with_constructor() {
    assert_eq!(python_evidence("def run():\n    with lock:\n        kit = QueueKit(tmp)\n        kit.send()", "kit", 4, 1), Some(("QueueKit".into(), 3)));
}

// Fork name-matcher.ts:22797: annotations match a parameter line ending in a comma.
#[test]
fn zut_python_evidence_parameter_trailing_comma() {
    assert_eq!(python_evidence("    def reply(self, job_id: str, status: ObservationStatus,\n        status.is_terminal()", "status", 2, 1), Some(("ObservationStatus".into(), 1)));
}

// Fork name-matcher.ts:22787,22790: Django manager's model precedes the constructor pattern.
#[test]
fn zut_python_evidence_django_manager_before_constructor() {
    assert_eq!(python_evidence("def run():\n    g = Group.objects.create(name=x)\n    g.save()", "g", 3, 1), Some(("Group".into(), 2)));
}

// Fork bug, name-matcher.ts:22791,22796: its comment promises `pkg.Logger`, but the regex cannot read a
// lowercase prefix.
#[test]
fn zut_python_evidence_quoted_annotations() {
    for source in ["def run():\n    lg: \"Logger\"\n    lg.info()", "def run():\n    lg: 'Pkg.Logger'\n    lg.info()"] {
        assert_eq!(python_evidence(source, "lg", 3, 1), Some(("Logger".into(), 2)), "{source}");
    }
    assert_eq!(python_evidence("def run():\n    lg: 'pkg.Logger'\n    lg.info()", "lg", 3, 1), None);
}

// Fork name-matcher.ts:22790: keyword arguments ending in comma are not assignments.
#[test]
fn zut_python_evidence_rejects_keyword_argument() {
    assert_eq!(python_evidence("def run():\n    f(prefix=IPNetwork(x),\n    prefix.go()", "prefix", 3, 1), None);
}

// Fork name-matcher.ts:22790: equality and lowercase callees are not constructor bindings.
#[test]
fn zut_python_evidence_rejects_equality_and_lowercase_callee() {
    assert_eq!(python_evidence("def run():\n    x == Foo(1)\n    x.go()", "x", 3, 1), None);
    assert_eq!(python_evidence("def run():\n    conn = sqlite3.connect(p)\n    conn.go()", "conn", 3, 1), None);
}

// Fork name-matcher.ts:22740-22748,22790: a semicolon begins another statement.
#[test]
fn zut_python_evidence_semicolon_statement() {
    assert_eq!(python_evidence("def run():\n    a = 1; kit = QueueKit(tmp)\n    kit.send()", "kit", 3, 1), Some(("QueueKit".into(), 2)));
}

// Fork name-matcher.ts:23591-23594: scan stops at the enclosing function.
#[test]
fn zut_python_evidence_does_not_cross_function() {
    assert_eq!(python_evidence("kit = QueueKit(tmp)\ndef run():\n    kit.send()", "kit", 3, 2), None);
}

// Fork name-matcher.ts:23645-23646,23659-23661: the nearest declaration wins inside the scan window.
#[test]
fn zut_python_evidence_nearest_declaration_wins() {
    assert_eq!(python_evidence("def run():\n    kit = Old()\n    kit = QueueKit(tmp)\n    kit.send()", "kit", 4, 1), Some(("QueueKit".into(), 3)));
}

// Fork name-matcher.ts:23453,23592: nearest declaration within the enclosing function.
#[test]
fn zut_js_evidence_scans_each_js_language_from_the_nearest_line() {
    for language in [Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("use.ts", "function run() {\nlet x: Old;\nconst x = new foo.Bar();\nx.go();\n}");
        let mut function = node("f", NodeKind::Function, "run", "run", "use.ts", language, 1);
        function.end_line = 5;
        ctx.add_node(function);
        let r = uref("f", "x.go", EdgeKind::Calls.into(), "use.ts", language, 4);
        assert_eq!(infer_local_receiver_evidence("x", &r, &ctx), Some(("Bar".into(), 3)), "{language:?}");
    }
}

// Fork name-matcher.ts:23453,23592: absent a function, scan back to line one.
#[test]
fn zut_js_evidence_finds_a_distant_top_level_declaration() {
    let mut ctx = MemoryContext::default();
    let source = format!("let cache = new BoundedTTLCache();\n{}cache.clear();", "\n".repeat(2000));
    ctx.add_file("use.js", &source);
    let r = uref("f", "cache.clear", EdgeKind::Calls.into(), "use.js", Language::Javascript, 2002);
    assert_eq!(infer_local_receiver_evidence("cache", &r, &ctx), Some(("BoundedTTLCache".into(), 1)));
}

// Fork name-matcher.ts:23453,23592: do not scan another function's local declaration.
#[test]
fn zut_js_evidence_stops_at_the_enclosing_function() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.js", "function old() { const x = new Old(); }\nfunction run() {\nconst y = new New();\nx.go(); y.go();\n}");
    let mut function = node("f", NodeKind::Function, "run", "run", "use.js", Language::Javascript, 2);
    function.end_line = 5;
    ctx.add_node(function);
    let r = uref("f", "x.go", EdgeKind::Calls.into(), "use.js", Language::Javascript, 4);
    assert_eq!(infer_local_receiver_evidence("y", &r, &ctx), Some(("New".into(), 3)));
    assert_eq!(infer_local_receiver_evidence("x", &r, &ctx), None);
}

// Fork name-matcher.ts:23621: JavaScript line.length counts UTF-16 units, not UTF-8 bytes.
#[test]
fn zut_js_evidence_reads_long_utf8_lines_under_the_utf16_limit() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.ts", &format!("const x = new Pool(); // {}\nx.go();", "Я".repeat(6000)));
    let r = uref("f", "x.go", EdgeKind::Calls.into(), "use.ts", Language::Typescript, 2);
    assert_eq!(infer_local_receiver_evidence("x", &r, &ctx), Some(("Pool".into(), 1)));
}

// Fork name-matcher.ts:23621: a line over 10,000 UTF-16 units is skipped.
#[test]
fn zut_js_evidence_skips_long_utf16_lines() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.ts", &format!("let x: Old;\nx = new Pool(); // {}\nx.go();", "😀".repeat(6000)));
    let r = uref("f", "x.go", EdgeKind::Calls.into(), "use.ts", Language::Typescript, 3);
    assert_eq!(infer_local_receiver_evidence("x", &r, &ctx), Some(("Old".into(), 1)));
}

// Fork name-matcher.ts:23485-23502, :23592-23594, :23718-23727: a CFML scope prefix is scanned as the bare name;
// `variables.` and `this.` from line one and then below the call, `local.` and `arguments.` in the function only.
#[test]
fn zut_cfml_evidence_reads_scoped_receivers() {
    let mut ctx = MemoryContext::default();
    let source = "component {\nproperty name=\"svc\" inject=\"Injected\";\nfunction init() { other = new Other(); }\n\
function go() {\nVARIABLES.svc.save(); local.svc.save(); other.save(); variables.later.save(); this.other.save();\n}\n\
function setup() { later = new Later(); }\n}\n";
    ctx.add_file("Main.cfc", source);
    let mut function = node("f", NodeKind::Method, "go", "Main::go", "Main.cfc", Language::Cfscript, 4);
    function.end_line = 6;
    ctx.add_node(function);
    let r = uref("f", "svc.save", EdgeKind::Calls.into(), "Main.cfc", Language::Cfscript, 5);
    for (receiver, expected) in [
        ("VARIABLES.svc", Some(("Injected".to_string(), 2))),
        ("local.svc", None),
        ("arguments.other", None),
        ("other", None),
        ("this.other", Some(("Other".to_string(), 3))),
        ("variables.later", Some(("Later".to_string(), 7))),
        ("server.svc", None),
    ] {
        assert_eq!(infer_local_receiver_evidence(receiver, &r, &ctx), expected, "{receiver}");
    }
}

// Fork name-matcher.ts:22908, :23592: a Luau typed parameter on the function's own line types the receiver of a
// colon call below it, as its last segment.
#[test]
fn zut_lua_evidence_reads_a_typed_parameter_on_the_function_line() {
    for language in [Language::Lua, Language::Luau] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("t.luau", "return function(ctx: Test.TestContext)\n\tctx:Describe(\"Some test\", function()\nend");
        let mut function = node("f", NodeKind::Function, "test", "test", "t.luau", language, 1);
        function.end_line = 3;
        ctx.add_node(function);
        let r = uref("f", "ctx:Describe", EdgeKind::Calls.into(), "t.luau", language, 2);
        assert_eq!(infer_local_receiver_evidence("ctx", &r, &ctx), Some(("TestContext".into(), 1)), "{language:?}");
    }
}
