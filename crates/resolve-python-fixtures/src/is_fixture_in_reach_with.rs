//! Whether a pytest fixture is in a test file's reach, with the fixture predicates wired together.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use crate::is_decorated_fixture::is_decorated_fixture;
use crate::is_fixture_in_reach::is_fixture_in_reach;
use crate::is_pytest_fixture::is_pytest_fixture;
use crate::plugged_fixture_modules::plugged_fixture_modules;

/// Whether a test at `file_path` can take `n` as a fixture by name (fork `isFixtureInReach` with `isPytestFixture`,
/// `isDecoratedFixture` and `pluggedFixtureModules`, name-matcher.ts:4690-4732,4776-4789). `read_lines(path, walk)`
/// calls `walk` with the lines of the file at `path` (`&[]` when it cannot be read) and returns its answer: it is the
/// one thing each caller supplies, so a caller with its own file store lends lines from there. It is asked only for
/// `n`'s file, and only when `n` is a Python function that neither the paths nor its kept decorators settle.
pub fn is_fixture_in_reach_with(
    n: &Node,
    file_path: &str,
    ctx: &dyn ResolutionContext,
    read_lines: &dyn Fn(&str, &mut dyn FnMut(&[String]) -> bool) -> bool,
) -> bool {
    is_fixture_in_reach(
        n,
        file_path,
        || is_pytest_fixture(n, || is_decorated_fixture(n, |walk| read_lines(&n.file_path, walk))),
        || plugged_fixture_modules(file_path, ctx),
    )
}
