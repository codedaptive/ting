// codechi:test rit
use super::is_decorated_fixture;
use ::resolve_base::context::{file_lines, MemoryContext};
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

/// Whether `n` is decorated as a fixture, its lines read from `ctx` with `file_lines`.
fn decorated_in(n: &Node, ctx: &MemoryContext) -> bool {
    is_decorated_fixture(n, |walk| walk(&file_lines(ctx, &n.file_path).unwrap_or_default()))
}

/// Whether the function `red` on `line` of `source` is decorated as a fixture.
fn decorated(source: &str, line: u32) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("fixtures.py", source);
    let n = node("red", NodeKind::Function, "red", "red", "fixtures.py", Language::Python, line);
    decorated_in(&n, &ctx)
}

// Fork name-matcher.ts:4776-4788: only Python functions consult the lent decorator lines.
#[test]
fn zut_decorated_fixture_lent_lines_and_non_functions() {
    let rust = node("r", NodeKind::Function, "runner", "runner", "a.rs", Language::Rust, 4);
    let class = node("c", NodeKind::Class, "runner", "runner", "a.py", Language::Python, 4);
    assert!(!is_decorated_fixture(&rust, |_| panic!("non-Python node read lines")));
    assert!(!is_decorated_fixture(&class, |_| panic!("non-function read lines")));

    let function = node("f", NodeKind::Function, "runner", "runner", "a.py", Language::Python, 4);
    let lines = ["@pytest.fixture(", "  scope=\"session\",", ")", "def runner(): pass"].map(String::from);
    assert!(is_decorated_fixture(&function, |walk| walk(&lines)));
}

// Fork name-matcher.ts:4776-4788: fixture decorators can carry arguments across lines.
#[test]
fn zut_decorated_fixture_multiline_arguments() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "@pytest.fixture(\n    scope='module',\n)\ndef runner(): pass\n");
    let mut n = node("runner", NodeKind::Function, "runner", "runner", "a.py", Language::Python, 4);
    n.end_line = 4;
    assert!(decorated_in(&n, &ctx));
}

// Fork name-matcher.ts:4776-4788: a single-line decorator with keyword arguments also qualifies.
#[test]
fn zut_decorated_fixture_single_line_arguments() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "@pytest.fixture(scope=\"module\")\ndef runner(): pass\n");
    let mut n = node("runner", NodeKind::Function, "runner", "runner", "a.py", Language::Python, 2);
    n.end_line = 2;
    assert!(decorated_in(&n, &ctx));
}

// Fork name-matcher.ts:4776-4788: unrelated decorators are not fixtures.
#[test]
fn zut_decorated_fixture_rejects_unrelated_decorator() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "@pytest.mark.slow\ndef runner(): pass\n");
    let mut n = node("runner", NodeKind::Function, "runner", "runner", "a.py", Language::Python, 2);
    n.end_line = 2;
    assert!(!decorated_in(&n, &ctx));
}

/// Fork name-matcher.ts:4781-4786: the decorator lines are read upward; other decorators are passed, the first line
/// that is no decorator ends the search, and only `@fixture` / `@a.b.fixture` as a whole word counts.
#[test]
fn zut_python_decorated_fixture_walks_decorator_lines() {
    for (source, line, expected) in [
        ("@fixture\ndef red():\n", 2, true),
        ("@pytest.fixture\n@other\ndef red():\n", 3, true),
        ("@pytest.fixture\nx = 1\ndef red():\n", 3, false),
        ("@pytest.fixtures\ndef red():\n", 2, false),
        ("@pytest.fixture\ndef red():\n", 1, false),
    ] {
        assert_eq!(decorated(source, line), expected, "{source:?} at {line}");
    }
}

/// Fork name-matcher.ts:4783-4784: lines inside a decorator's open parentheses are passed.
#[test]
fn zut_python_decorated_fixture_passes_decorator_arguments() {
    assert!(decorated("@pytest.fixture(\n    params=[1,\n            2],\n)\ndef red():\n", 5));
}

mod integration {
    use super::*;

    /// Fork name-matcher.ts:4776-4787: multiline decorators above a Python function identify fixtures.
    #[test]
    fn zit_python_decorated_fixture_multiline_and_kind() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("fixtures.py", "@pytest.fixture(\n    scope='module'\n)\ndef red():\n    pass\n");
        let mut n = node("red", NodeKind::Function, "red", "red", "fixtures.py", Language::Python, 4);
        assert!(decorated_in(&n, &ctx));
        n.kind = NodeKind::Method;
        assert!(!decorated_in(&n, &ctx));
        n.kind = NodeKind::Function;
        n.language = Language::Ruby;
        assert!(!decorated_in(&n, &ctx));
    }
}
