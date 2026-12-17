// codechi:test rit
use super::is_pytest_fixture;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn never() -> bool {
    unreachable!("the answer does not need the decorator lines")
}

/// Fork name-matcher.ts:4691: anything a conftest.py defines is a fixture, without reading its decorator lines;
/// a file merely ending in `conftest.py` is not one.
#[test]
fn zut_pytest_fixture_conftest_path() {
    for path in ["conftest.py", "tests/conftest.py"] {
        let n = node("red", NodeKind::Variable, "red", "red", path, Language::Python, 1);
        assert!(is_pytest_fixture(&n, never), "{path}");
    }
    let n = node("red", NodeKind::Function, "red", "red", "myconftest.py", Language::Python, 1);
    assert!(!is_pytest_fixture(&n, || false));
}

/// Fork name-matcher.ts:4691: kept decorators name a fixture as `fixture` at the start or after a `.`, as a whole word.
#[test]
fn zut_pytest_fixture_decorator_metadata() {
    let mut n = node("red", NodeKind::Function, "red", "red", "other.py", Language::Python, 1);
    for (decorator, expected) in [
        ("fixture", true),
        ("pytest.fixture", true),
        ("pytest.fixture(scope='module')", true),
        ("pytest.fixtures", false),
        ("prefixture", false),
    ] {
        n.decorators = Some(vec!["other".into(), decorator.into()]);
        assert_eq!(is_pytest_fixture(&n, || false), expected, "{decorator}");
    }
}

/// Fork name-matcher.ts:4692: with neither a conftest path nor fixture metadata, the decorator lines decide.
#[test]
fn zut_pytest_fixture_asks_decorated_last() {
    let n = node("red", NodeKind::Function, "red", "red", "other.py", Language::Python, 1);
    assert!(is_pytest_fixture(&n, || true));
    assert!(!is_pytest_fixture(&n, || false));
}

mod integration {
    use super::*;
    use super::super::is_decorated_fixture;
    use ::resolve_base::context::{file_lines, MemoryContext};
    use ::shared::Node;

    /// `is_pytest_fixture` with the real `is_decorated_fixture`, its lines read from `ctx` with `file_lines`.
    fn fixture_in(n: &Node, ctx: &MemoryContext) -> bool {
        is_pytest_fixture(n, || {
            is_decorated_fixture(n, |walk| walk(&file_lines(ctx, &n.file_path).unwrap_or_default()))
        })
    }

    /// Fork name-matcher.ts:4690-4692: conftest nodes and fixture decorator metadata identify fixtures.
    #[test]
    fn zit_pytest_fixture_conftest_and_metadata() {
        let ctx = MemoryContext::default();
        let fixture = |n: &Node| fixture_in(n, &ctx);
        let mut n = node("red", NodeKind::Function, "red", "red", "conftest.py", Language::Python, 1);
        assert!(fixture(&n));
        n.file_path = "other.py".into();
        assert!(!fixture(&n));
        n.decorators = Some(vec!["pytest.fixture".into()]);
        assert!(fixture(&n));
        n.decorators = Some(vec!["pytest.fixtures".into()]);
        assert!(!fixture(&n));
    }

    /// Fork name-matcher.ts:4690-4692,4776-4789: source decorator lines identify a fixture without node metadata.
    #[test]
    fn zit_pytest_fixture_detects_source_decorator() {
        for (source, expected) in [
            ("import pytest\n\n@pytest.fixture\ndef red():\n    return 1\n", true),
            ("import pytest\n\n\ndef red():\n    return 1\n", false),
        ] {
            let mut ctx = MemoryContext::default();
            ctx.add_file("fixtures.py", source);
            let n = node("red", NodeKind::Function, "red", "red", "fixtures.py", Language::Python, 4);
            assert_eq!(fixture_in(&n, &ctx), expected);
        }
    }

    // Fork name-matcher.ts:4690-4693: conftest functions and nodes with fixture decorators qualify.
    #[test]
    fn zit_pytest_fixture_conftest_and_node_decorators() {
        let ctx = MemoryContext::default();
        let mut conftest = node("a", NodeKind::Function, "a", "a", "tests/conftest.py", Language::Python, 1);
        conftest.end_line = 1;
        let mut decorated = node("b", NodeKind::Function, "b", "b", "tests/helpers.py", Language::Python, 1);
        decorated.end_line = 1;
        decorated.decorators = Some(vec!["pytest.fixture".into()]);
        let mut plain = node("c", NodeKind::Function, "c", "c", "tests/helpers.py", Language::Python, 1);
        plain.end_line = 1;
        assert!(fixture_in(&conftest, &ctx));
        assert!(fixture_in(&decorated, &ctx));
        assert!(!fixture_in(&plain, &ctx));
    }
}
