// codechi:test rit
use super::is_fixture_in_reach;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn fixture_at(path: &str) -> Node {
    node("red", NodeKind::Function, "red", "red", path, Language::Python, 1)
}

fn never<T>() -> T {
    unreachable!("the answer does not need this fact")
}

/// Fork name-matcher.ts:4702: the test's own module's node is in reach exactly when it is a fixture.
#[test]
fn zut_fixture_reach_own_module_asks_fixture() {
    let n = fixture_at("tests/test_a.py");
    assert!(is_fixture_in_reach(&n, "tests/test_a.py", || true, never));
    assert!(!is_fixture_in_reach(&n, "tests/test_a.py", || false, never));
}

/// Fork name-matcher.ts:4703-4704: a conftest.py is in reach from its own directory and below, never a sibling's or a
/// directory merely sharing its name's prefix, and is not asked whether it is a fixture.
#[test]
fn zut_fixture_reach_conftest_parent_root_not_sibling() {
    for (conftest, expected) in [
        ("conftest.py", true),
        ("tests/conftest.py", true),
        ("tests/unit/conftest.py", true),
        ("other/conftest.py", false),
        ("tes/conftest.py", false),
    ] {
        assert_eq!(is_fixture_in_reach(&fixture_at(conftest), "tests/unit/test_a.py", never, never), expected, "{conftest}");
    }
}

/// Fork name-matcher.ts:4703-4704: an absolute-root conftest has an empty directory and reaches every test.
#[test]
fn zut_fixture_reach_absolute_root_conftest() {
    assert!(is_fixture_in_reach(&fixture_at("/conftest.py"), "tests/unit/test_a.py", never, never));
}

/// Fork name-matcher.ts:4707-4708: another module's node is in reach only as a fixture in a plugged module, matched
/// whole or after a `/`.
#[test]
fn zut_fixture_reach_plugged_modules_need_fixture() {
    let plugged = || vec!["fixtures/cli.py".to_owned()];
    for (path, expected) in [("fixtures/cli.py", true), ("src/fixtures/cli.py", true), ("xfixtures/cli.py", false)] {
        assert_eq!(is_fixture_in_reach(&fixture_at(path), "tests/test_a.py", || true, plugged), expected, "{path}");
    }
    assert!(!is_fixture_in_reach(&fixture_at("fixtures/cli.py"), "tests/test_a.py", || false, never));
}

mod integration {
    use super::*;
    use super::super::is_fixture_in_reach_with;
    use ::resolve_base::context::{file_lines, MemoryContext};

    /// `is_fixture_in_reach_with`, its lines read from `ctx` with `file_lines`.
    fn in_reach(n: &Node, file_path: &str, ctx: &MemoryContext) -> bool {
        is_fixture_in_reach_with(n, file_path, ctx, &|path, walk| walk(&file_lines(ctx, path).unwrap_or_default()))
    }

    /// Fork name-matcher.ts:4701-4708: a parent conftest is in reach, a sibling conftest is not.
    #[test]
    fn zit_fixture_reach_parent_not_sibling() {
        let ctx = MemoryContext::default();
        let mut n = node("red", NodeKind::Function, "red", "red", "tests/conftest.py", Language::Python, 1);
        assert!(in_reach(&n, "tests/unit/test_a.py", &ctx));
        n.file_path = "other/conftest.py".into();
        assert!(!in_reach(&n, "tests/unit/test_a.py", &ctx));
    }

    /// Fork name-matcher.ts:4705-4708,4724-4726: only decorated fixtures in plugged modules are in reach.
    #[test]
    fn zit_fixture_reach_star_and_plugin_modules() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("tests/conftest.py", "from fixtures.cli import *\npytest_plugins = ['fixtures.db']\n");
        for path in ["fixtures/cli.py", "fixtures/db.py"] {
            let mut n = node("red", NodeKind::Function, "red", "red", path, Language::Python, 1);
            n.decorators = Some(vec!["pytest.fixture".into()]);
            assert!(in_reach(&n, "tests/unit/test_a.py", &ctx));
            n.decorators = None;
            assert!(!in_reach(&n, "tests/unit/test_a.py", &ctx));
        }
    }

    // Fork name-matcher.ts:4701-4708: ancestor conftest is visible but a sibling conftest is not.
    #[test]
    fn zit_fixture_reach_ancestor_and_sibling() {
        let ctx = MemoryContext::default();
        let mut parent = node("parent", NodeKind::Function, "runner", "runner", "tests/conftest.py", Language::Python, 1);
        parent.end_line = 1;
        let mut sibling = node("sibling", NodeKind::Function, "runner", "runner", "other/conftest.py", Language::Python, 1);
        sibling.end_line = 1;
        assert!(in_reach(&parent, "tests/unit/test_x.py", &ctx));
        assert!(!in_reach(&sibling, "tests/unit/test_x.py", &ctx));
    }

    // Fork name-matcher.ts:4702: a function in the test's own module is in reach only when it is a fixture.
    #[test]
    fn zit_fixture_reach_own_module_needs_fixture() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("tests/test_x.py", "@pytest.fixture\ndef runner(): pass\ndef helper(): pass\n");
        let fixture = node("f", NodeKind::Function, "runner", "runner", "tests/test_x.py", Language::Python, 2);
        let plain = node("p", NodeKind::Function, "helper", "helper", "tests/test_x.py", Language::Python, 3);
        assert!(in_reach(&fixture, "tests/test_x.py", &ctx));
        assert!(!in_reach(&plain, "tests/test_x.py", &ctx));
    }

    // Fork name-matcher.ts:4705-4708: a fixture in a module an ancestor conftest star-imports is in reach; the same
    // fixture in a module nothing plugs in, or a plain function in the plugged module, is not.
    #[test]
    fn zit_fixture_reach_plugged_module() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("tests/conftest.py", "from tests.fixtures.cli import *\n");
        let mut plugged = node("a", NodeKind::Function, "runner", "runner", "tests/fixtures/cli.py", Language::Python, 1);
        plugged.decorators = Some(vec!["pytest.fixture".into()]);
        let mut unplugged = plugged.clone();
        unplugged.file_path = "tests/fixtures/other.py".into();
        let plain = node("c", NodeKind::Function, "runner", "runner", "tests/fixtures/cli.py", Language::Python, 1);
        assert!(in_reach(&plugged, "tests/unit/test_x.py", &ctx));
        assert!(!in_reach(&unplugged, "tests/unit/test_x.py", &ctx));
        assert!(!in_reach(&plain, "tests/unit/test_x.py", &ctx));
    }
}
