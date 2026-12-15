//! Tests for `inline_facts`.

use extract_inline_facts::{FunctionPosition, InlineBody, InlineFactsAnswer, InlineParam, InlineReason};
use extract_inline_facts::inline_facts;
use ::shared_model::Language::{Go, Python, Rust};
use InlineFactsAnswer::{NoFunction, Unsupported};
use InlineReason::{Captures, Defer, MultiReturn, NotSingleStatement, Spawn};

fn facts(reasons: &[InlineReason], body: Option<&str>, params: &[(Option<&str>, &str)]) -> InlineFactsAnswer {
    InlineFactsAnswer::Facts {
        reasons: reasons.to_vec(),
        body: body.map(|body| InlineBody {
            body: body.to_owned(),
            params: params.iter().map(|(name, text)| InlineParam {
                name: name.map(str::to_owned),
                text: (*text).to_owned(),
            }).collect(),
        }),
    }
}

#[test]
fn inline_facts_reports_each_function() {
    // Each row gives the index position, source and expected answer independently.
    let rows = [
        ("rust add", Rust, 1, 0, "fn add(a: i32, b: i32) -> i32 { a + b }", facts(&[], Some("a + b"), &[(Some("a"), "a: i32"), (Some("b"), "b: i32")])),
        ("rust return", Rust, 1, 0, "fn f(x: i32) -> i32 { return x + 1; }", facts(&[], Some("x + 1"), &[(Some("x"), "x: i32")])),
        ("rust expression statement", Rust, 1, 0, "fn f(x: i32) { foo(x); }", facts(&[], Some("foo(x)"), &[(Some("x"), "x: i32")])),
        ("python return", Python, 1, 0, "def f(x):\n    return x * 2\n", facts(&[], Some("x * 2"), &[(Some("x"), "x")])),
        ("python docstring", Python, 1, 0, "def f(x):\n    \"\"\"documentation\"\"\"\n    return x + 1\n", facts(&[], Some("x + 1"), &[(Some("x"), "x")])),
        ("python method", Python, 2, 4, "class C:\n    def f(self, x):\n        return x\n", facts(&[], Some("x"), &[(Some("self"), "self"), (Some("x"), "x")])),
        ("python classmethod", Python, 3, 4, "class C:\n    @classmethod\n    def f(cls):\n        return cls\n", facts(&[], Some("cls"), &[(Some("cls"), "cls")])),
        ("rust method", Rust, 2, 4, "impl C {\n    pub fn f(&self, mut x: i32) -> i32 { x }\n}", facts(&[], Some("x"), &[(Some("self"), "&self"), (Some("x"), "mut x: i32")])),
        ("rust mutable self", Rust, 2, 4, "impl C {\n    fn f(&mut self) { work(); }\n}", facts(&[], Some("work()"), &[(Some("self"), "&mut self")])),
        ("rust owned mutable self", Rust, 2, 4, "impl C {\n    fn f(mut self) { work(); }\n}", facts(&[], Some("work()"), &[(Some("self"), "mut self")])),
        ("rust pattern", Rust, 1, 0, "fn f((a, b): (i32, i32)) -> i32 { a + b }", facts(&[], Some("a + b"), &[(None, "(a, b): (i32, i32)")])),
        ("python parameter forms", Python, 1, 0, "def f(x, /, y=1, *args, z: int = 2, **kw):\n    return x\n", facts(&[], Some("x"), &[(Some("x"), "x"), (Some("y"), "y=1"), (Some("args"), "*args"), (Some("z"), "z: int = 2"), (Some("kw"), "**kw")])),
        ("python bare star", Python, 1, 0, "def f(x, *, y=1):\n    return y\n", facts(&[], Some("y"), &[(Some("x"), "x"), (Some("y"), "y=1")])),
        ("rust attribute before pub", Rust, 2, 0, "#[inline]\npub fn f() -> u8 { 1 }", facts(&[], Some("1"), &[])),
        ("rust async", Rust, 1, 0, "async fn f(x: u8) -> u8 { x }", facts(&[Defer], Some("x"), &[(Some("x"), "x: u8")])),
        ("python async", Python, 1, 0, "async def f(x):\n    return x\n", facts(&[Defer], Some("x"), &[(Some("x"), "x")])),
        ("rust let", Rust, 1, 0, "fn f() { let x = 1; x; }", facts(&[Defer, NotSingleStatement], None, &[])),
        ("rust if let", Rust, 1, 0, "fn f(y: Option<i32>) -> i32 { if let Some(x) = y { x } else { 0 } }", facts(&[Defer], Some("if let Some(x) = y { x } else { 0 }"), &[(Some("y"), "y: Option<i32>")])),
        ("rust while let", Rust, 1, 0, "fn f() { while let Some(x) = next() { use_it(x); } }", facts(&[Defer], Some("while let Some(x) = next() { use_it(x); }"), &[])),
        ("rust defer macro", Rust, 1, 0, "fn f() { defer! { cleanup(); } }", facts(&[Defer], Some("defer! { cleanup(); }"), &[])),
        ("rust qualified defer macro", Rust, 1, 0, "fn f() { scopeguard::defer!(cleanup()); }", facts(&[Defer], Some("scopeguard::defer!(cleanup())"), &[])),
        ("python yield", Python, 1, 0, "def f(x):\n    return (yield x)\n", facts(&[Defer], Some("(yield x)"), &[(Some("x"), "x")])),
        ("python finally", Python, 1, 0, "def f():\n    try:\n        work()\n    finally:\n        cleanup()\n    return 1\n", facts(&[Defer, NotSingleStatement], None, &[])),
        ("python with", Python, 1, 0, "def f():\n    with lock:\n        work()\n    return 1\n", facts(&[Defer, NotSingleStatement], None, &[])),
        ("python async with", Python, 1, 0, "async def f():\n    async with lock:\n        work()\n    return 1\n", facts(&[Defer, NotSingleStatement], None, &[])),
        ("python nested yield excluded", Python, 1, 0, "def f():\n    return lambda: (yield 1)\n", facts(&[], Some("lambda: (yield 1)"), &[])),
        ("python nested def yield excluded", Python, 1, 0, "def f():\n    def g():\n        yield 1\n    return g\n", facts(&[NotSingleStatement], None, &[])),
        ("rust spawn", Rust, 1, 0, "fn f() { std::thread::spawn(h); }", facts(&[Spawn], Some("std::thread::spawn(h)"), &[])),
        ("rust spawn blocking", Rust, 1, 0, "fn f() { rt.spawn_blocking(h); }", facts(&[Spawn], Some("rt.spawn_blocking(h)"), &[])),
        ("rust spawn local", Rust, 1, 0, "fn f() { tokio::spawn_local(h); }", facts(&[Spawn], Some("tokio::spawn_local(h)"), &[])),
        ("rust scope", Rust, 1, 0, "fn f() { thread::scope(h); }", facts(&[Spawn], Some("thread::scope(h)"), &[])),
        ("rust spawn macro", Rust, 1, 0, "fn f() { runtime::spawn!(h); }", facts(&[Spawn], Some("runtime::spawn!(h)"), &[])),
        ("python Thread", Python, 1, 0, "def f():\n    return threading.Thread(target=f)\n", facts(&[Spawn], Some("threading.Thread(target=f)"), &[])),
        ("python Process", Python, 1, 0, "def f():\n    return multiprocessing.Process(target=f)\n", facts(&[Spawn], Some("multiprocessing.Process(target=f)"), &[])),
        ("python Timer", Python, 1, 0, "def f():\n    return threading.Timer(1, f)\n", facts(&[Spawn], Some("threading.Timer(1, f)"), &[])),
        ("python start_new_thread", Python, 1, 0, "def f():\n    return _thread.start_new_thread(g, ())\n", facts(&[Spawn], Some("_thread.start_new_thread(g, ())"), &[])),
        ("python create_task", Python, 1, 0, "def f(c):\n    return asyncio.create_task(c)\n", facts(&[Spawn], Some("asyncio.create_task(c)"), &[(Some("c"), "c")])),
        ("python ensure_future", Python, 1, 0, "def f(c):\n    return asyncio.ensure_future(c)\n", facts(&[Spawn], Some("asyncio.ensure_future(c)"), &[(Some("c"), "c")])),
        ("python run_in_executor", Python, 1, 0, "def f():\n    return loop.run_in_executor(pool, g)\n", facts(&[Spawn], Some("loop.run_in_executor(pool, g)"), &[])),
        ("python submit", Python, 1, 0, "def f():\n    return pool.submit(g)\n", facts(&[Spawn], Some("pool.submit(g)"), &[])),
        ("python spawn", Python, 1, 0, "def f():\n    return worker.spawn(g)\n", facts(&[Spawn], Some("worker.spawn(g)"), &[])),
        ("rust nested spawn", Rust, 1, 0, "fn f() { wrap(tokio::spawn(h)); }", facts(&[Spawn], Some("wrap(tokio::spawn(h))"), &[])),
        ("python nested spawn", Python, 1, 0, "def f():\n    return wrap(pool.submit(g))\n", facts(&[Spawn], Some("wrap(pool.submit(g))"), &[])),
        ("rust capture parameter", Rust, 2, 4, "fn outer(x: i32) {\n    fn inner() -> i32 { x }\n}", facts(&[Captures], Some("x"), &[])),
        ("rust capture local", Rust, 3, 4, "fn outer() {\n    let x = 1;\n    fn inner() -> i32 { x }\n}", facts(&[Captures], Some("x"), &[])),
        ("rust own parameter not capture", Rust, 2, 4, "fn outer(x: i32) {\n    fn inner(x: i32) -> i32 { x }\n}", facts(&[], Some("x"), &[(Some("x"), "x: i32")])),
        ("rust unknown not capture", Rust, 2, 4, "fn outer() {\n    fn inner() -> i32 { unknown }\n}", facts(&[], Some("unknown"), &[])),
        ("python capture parameter", Python, 2, 4, "def outer(x):\n    def inner():\n        return x\n", facts(&[Captures], Some("x"), &[])),
        ("python capture local", Python, 3, 4, "def outer():\n    x = 1\n    def inner():\n        return x\n", facts(&[Captures], Some("x"), &[])),
        ("python own parameter not capture", Python, 2, 4, "def outer(x):\n    def inner(x):\n        return x\n", facts(&[], Some("x"), &[(Some("x"), "x")])),
        ("python unknown not capture", Python, 2, 4, "def outer():\n    def inner():\n        return unknown\n", facts(&[], Some("unknown"), &[])),
        ("python nonlocal", Python, 3, 4, "def outer():\n    x = 1\n    def inner():\n        nonlocal x\n        return x\n", facts(&[Captures, NotSingleStatement], None, &[])),
        ("python top-level global", Python, 1, 0, "def f():\n    global x\n    return x\n", facts(&[Captures, NotSingleStatement], None, &[])),
        ("rust nested return", Rust, 1, 0, "fn f(c: bool) -> i32 { if c { return 1 } 2 }", facts(&[MultiReturn, NotSingleStatement], None, &[])),
        ("rust question mark", Rust, 1, 0, "fn f() -> Option<i32> { Some(g()?) }", facts(&[MultiReturn], Some("Some(g()?)"), &[])),
        ("rust nested closure question excluded", Rust, 1, 0, "fn f() { || g()? }", facts(&[], Some("|| g()?"), &[])),
        ("rust tail tuple", Rust, 1, 0, "fn f(a: i32, b: i32) -> (i32, i32) { (a, b) }", facts(&[MultiReturn], Some("(a, b)"), &[(Some("a"), "a: i32"), (Some("b"), "b: i32")])),
        ("rust returned tuple", Rust, 1, 0, "fn f() -> (i32, i32) { return (1, 2); }", facts(&[MultiReturn], Some("(1, 2)"), &[])),
        ("python tuple return", Python, 1, 0, "def f(a, b):\n    return a, b\n", facts(&[MultiReturn], Some("a, b"), &[(Some("a"), "a"), (Some("b"), "b")])),
        ("python parenthesized tuple return", Python, 1, 0, "def f(a, b):\n    return (a, b)\n", facts(&[MultiReturn], Some("(a, b)"), &[(Some("a"), "a"), (Some("b"), "b")])),
        ("python if return", Python, 1, 0, "def f(c):\n    if c:\n        return 1\n    return 2\n", facts(&[MultiReturn, NotSingleStatement], None, &[])),
        ("python for return", Python, 1, 0, "def f(xs):\n    for x in xs:\n        return x\n    return 0\n", facts(&[MultiReturn, NotSingleStatement], None, &[])),
        ("python while return", Python, 1, 0, "def f(c):\n    while c:\n        return 1\n    return 0\n", facts(&[MultiReturn, NotSingleStatement], None, &[])),
        ("python try return", Python, 1, 0, "def f():\n    try:\n        return g()\n    except ValueError:\n        pass\n    return 0\n", facts(&[MultiReturn, NotSingleStatement], None, &[])),
        ("python with return", Python, 1, 0, "def f():\n    with lock:\n        return 1\n    return 0\n", facts(&[Defer, MultiReturn, NotSingleStatement], None, &[])),
        ("python match return", Python, 1, 0, "def f(x):\n    match x:\n        case 1:\n            return 1\n    return 0\n", facts(&[MultiReturn, NotSingleStatement], None, &[])),
        ("rust empty body", Rust, 1, 0, "fn f() {}", facts(&[NotSingleStatement], None, &[])),
        ("rust multiple statements", Rust, 1, 0, "fn f() { a(); b(); }", facts(&[NotSingleStatement], None, &[])),
        ("python multiple statements", Python, 1, 0, "def f():\n    a()\n    b()\n", facts(&[NotSingleStatement], None, &[])),
        ("rust ordered reasons", Rust, 1, 0, "async fn f() { let x = g(); tokio::spawn(h()); }", facts(&[Defer, Spawn, NotSingleStatement], None, &[])),
        ("python ordered reasons", Python, 2, 4, "def outer(x):\n    async def inner():\n        pool.submit(x)\n        return x, 1\n", facts(&[Defer, Spawn, Captures, MultiReturn, NotSingleStatement], None, &[])),
        ("python pass", Python, 1, 0, "def f():\n    pass\n", facts(&[NotSingleStatement], None, &[])),
        ("python raise", Python, 1, 0, "def f():\n    raise ValueError()\n", facts(&[NotSingleStatement], None, &[])),
        ("python assert", Python, 1, 0, "def f(x):\n    assert x\n", facts(&[NotSingleStatement], None, &[])),
        ("python del", Python, 1, 0, "def f(x):\n    del x\n", facts(&[NotSingleStatement], None, &[])),
        ("python import", Python, 1, 0, "def f():\n    import os\n", facts(&[NotSingleStatement], None, &[])),
        ("python from import", Python, 1, 0, "def f():\n    from os import path\n", facts(&[NotSingleStatement], None, &[])),
        ("python assignment", Python, 1, 0, "def f():\n    x = 1\n", facts(&[NotSingleStatement], None, &[])),
        ("python augmented assignment", Python, 1, 0, "def f(x):\n    x += 1\n", facts(&[NotSingleStatement], None, &[])),
        ("python annotated assignment", Python, 1, 0, "def f():\n    x: int = 1\n", facts(&[NotSingleStatement], None, &[])),
        ("python lone if", Python, 1, 0, "def f(c):\n    if c:\n        g()\n", facts(&[NotSingleStatement], None, &[])),
        ("python lone global", Python, 1, 0, "def f():\n    global x\n", facts(&[Captures, NotSingleStatement], None, &[])),
        ("python lone nonlocal", Python, 3, 4, "def outer():\n    x = 1\n    def inner():\n        nonlocal x\n", facts(&[Captures, NotSingleStatement], None, &[])),
        ("python bare return", Python, 1, 0, "def f():\n    return\n", facts(&[NotSingleStatement], None, &[])),
        ("rust lone let", Rust, 1, 0, "fn f() { let x = 1; }", facts(&[Defer, NotSingleStatement], None, &[])),
        ("rust item in body", Rust, 1, 0, "fn f() { fn g() {} }", facts(&[NotSingleStatement], None, &[])),
        ("rust bare return", Rust, 1, 0, "fn f() { return; }", facts(&[NotSingleStatement], None, &[])),
        ("rust lone match", Rust, 1, 0, "fn f(x: u8) -> u8 { match x { _ => 1 } }", facts(&[], Some("match x { _ => 1 }"), &[(Some("x"), "x: u8")])),
        ("rust lone loop", Rust, 1, 0, "fn f() { loop { g(); } }", facts(&[], Some("loop { g(); }"), &[])),
        ("rust lone for", Rust, 1, 0, "fn f(xs: V) { for x in xs { g(x); } }", facts(&[], Some("for x in xs { g(x); }"), &[(Some("xs"), "xs: V")])),
        ("rust lone block", Rust, 1, 0, "fn f(x: u8) -> u8 { { x } }", facts(&[], Some("{ x }"), &[(Some("x"), "x: u8")])),
        ("rust blank position", Rust, 1, 0, "\nfn f() {}", NoFunction),
        ("python blank position", Python, 1, 0, "\ndef f():\n    return 1\n", NoFunction),
        ("rust struct", Rust, 1, 0, "struct C;", NoFunction),
        ("python class", Python, 1, 0, "class C:\n    pass\n", NoFunction),
        ("rust trait declaration", Rust, 2, 4, "trait T {\n    fn f(&self);\n}", facts(&[NotSingleStatement], None, &[])),
        ("rust async trait declaration", Rust, 2, 4, "trait T {\n    async fn f(&self);\n}", facts(&[Defer, NotSingleStatement], None, &[])),
        ("unsupported go", Go, 1, 0, "func f() {}", Unsupported),
        // Prefix `/* é😀 */ ` is 10 UTF-16 units: é is one, 😀 is two.
        ("rust utf16 column", Rust, 1, 10, "/* é😀 */ fn f() {}", facts(&[NotSingleStatement], None, &[])),
    ];

    let mut failed = Vec::new();
    for (name, language, start_line, start_column, content, expected) in rows {
        let actual = std::panic::catch_unwind(|| {
            inline_facts(content, language, FunctionPosition { start_line, start_column })
        });
        match actual {
            Ok(actual) if actual == expected => {}
            Ok(actual) => failed.push(format!("{name}: expected {expected:?}, got {actual:?}")),
            Err(_) => failed.push(format!("{name}: panicked")),
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
