// codechi:test rit
use super::is_fixture_in_reach_with;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};
use std::cell::RefCell;

mod integration {
    use super::*;

    fn candidate(path: &str, line: u32) -> Node {
        node("runner", NodeKind::Function, "runner", "runner", path, Language::Python, line)
    }

    // Fork name-matcher.ts:4703-4704: parent conftest reaches descendants, sibling conftest does not.
    #[test]
    fn zit_fixture_reach_with_parent_not_sibling() {
        let ctx = MemoryContext::default();
        let reader = |_: &str, _: &mut dyn FnMut(&[String]) -> bool| panic!("conftest read lines");
        assert!(is_fixture_in_reach_with(&candidate("tests/conftest.py", 1), "tests/unit/test_x.py", &ctx, &reader));
        assert!(!is_fixture_in_reach_with(&candidate("other/conftest.py", 1), "tests/unit/test_x.py", &ctx, &reader));
    }

    // Fork name-matcher.ts:4705-4708,4724,4776-4788: the star-imported module's decorated function is in reach.
    #[test]
    fn zit_fixture_reach_with_star_imported_decorated_function() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("tests/conftest.py", "from tests.fixtures.cli import *\n");
        let lines = ["@pytest.fixture", "def runner(): pass"].map(String::from);
        let reader = |_: &str, walk: &mut dyn FnMut(&[String]) -> bool| walk(&lines);
        assert!(is_fixture_in_reach_with(&candidate("tests/fixtures/cli.py", 2), "tests/unit/test_x.py", &ctx, &reader));
    }

    // Fork name-matcher.ts:4707: a plain function in an imported module is not a fixture.
    #[test]
    fn zit_fixture_reach_with_star_imported_plain_function() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("tests/conftest.py", "from tests.fixtures.cli import *\n");
        let lines = ["def runner(): pass"].map(String::from);
        let reader = |_: &str, walk: &mut dyn FnMut(&[String]) -> bool| walk(&lines);
        assert!(!is_fixture_in_reach_with(&candidate("tests/fixtures/cli.py", 1), "tests/unit/test_x.py", &ctx, &reader));
    }

    // Fork name-matcher.ts:4705-4708: a decorated function in an unplugged module is not in reach.
    #[test]
    fn zit_fixture_reach_with_unplugged_decorated_function() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("tests/conftest.py", "from tests.fixtures.cli import *\n");
        let lines = ["@pytest.fixture", "def runner(): pass"].map(String::from);
        let reader = |_: &str, walk: &mut dyn FnMut(&[String]) -> bool| walk(&lines);
        assert!(!is_fixture_in_reach_with(&candidate("tests/fixtures/other.py", 2), "tests/unit/test_x.py", &ctx, &reader));
    }

    // Fork name-matcher.ts:4703-4708,4776-4788: the reader lends candidate lines only, not the context's file text.
    #[test]
    fn zit_fixture_reach_with_reader_uses_candidate_file_and_lent_lines() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("tests/conftest.py", "from tests.fixtures.cli import *\n");
        ctx.add_file("tests/fixtures/cli.py", "\ndef runner(): pass\n");
        let paths = RefCell::new(Vec::new());
        let lines = ["@fixture", "def runner(): pass"].map(String::from);
        let reader = |path: &str, walk: &mut dyn FnMut(&[String]) -> bool| {
            paths.borrow_mut().push(path.to_owned());
            walk(&lines)
        };
        assert!(is_fixture_in_reach_with(&candidate("tests/conftest.py", 1), "tests/unit/test_x.py", &ctx, &reader));
        assert!(paths.borrow().is_empty());
        assert!(is_fixture_in_reach_with(&candidate("tests/fixtures/cli.py", 2), "tests/unit/test_x.py", &ctx, &reader));
        assert_eq!(*paths.borrow(), vec!["tests/fixtures/cli.py"]);
    }
}
