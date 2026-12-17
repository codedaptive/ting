// codechi:test rit
use super::plugged_fixture_modules;
use ::resolve_base::context::MemoryContext;

// Fork name-matcher.ts:4714-4731: star imports and pytest_plugins supply fixture module paths.
#[test]
fn zut_plugged_fixture_modules_imports_and_plugins() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("tests/conftest.py", "from tests.fixtures.cli import *\npytest_plugins = [\"a.b\"]\n");
    assert_eq!(plugged_fixture_modules("tests/sub/test_x.py", &ctx), vec!["tests/fixtures/cli.py", "a/b.py"]);
}

/// Fork name-matcher.ts:4721-4728: ancestors' star imports and pytest_plugins name module paths.
#[test]
fn zut_plugged_fixture_modules_walks_ancestors() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("conftest.py", "from tests.fixtures.cli import *\n");
    ctx.add_file("tests/conftest.py", "pytest_plugins = ['tests.fixtures.db']\n");
    ctx.add_file("other/conftest.py", "from sibling.fixture import *\n");
    assert_eq!(plugged_fixture_modules("tests/unit/test_a.py", &ctx),
        ["tests/fixtures/db.py", "tests/fixtures/cli.py"]);
}
