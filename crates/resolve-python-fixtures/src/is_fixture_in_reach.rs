//! Whether a pytest fixture is one a test file can take by name.

use std::sync::LazyLock;

use ::regex::Regex;
use shared_model::Node;

/// Fork `^(.*?)(?:^|\/)conftest\.py$` (name-matcher.ts:4703): a `conftest.py` and its directory.
static CONFTEST: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(.*?)(?:^|/)conftest\.py$").ok());

/// Whether a test at `file_path` can take `n` as a fixture by name (fork `isFixtureInReach`,
/// name-matcher.ts:4701-4709): a fixture its own module defines; anything the `conftest.py` of its directory or of a
/// directory above it defines (a `conftest.py` whose directory is empty, `conftest.py` or `/conftest.py`, reaches every
/// test); or a fixture in a module those `conftest.py` files pull in. Another test module's fixture is that module's
/// alone. `is_fixture` is whether `n` is a pytest fixture (`is_pytest_fixture`), and `plugged` the module files the
/// `conftest.py` files above `file_path` pull in (`plugged_fixture_modules`); each is asked only when the answer needs
/// it.
pub(crate) fn is_fixture_in_reach(
    n: &Node,
    file_path: &str,
    is_fixture: impl FnOnce() -> bool,
    plugged: impl FnOnce() -> Vec<String>,
) -> bool {
    if n.file_path == file_path {
        return is_fixture();
    }
    if let Some(conftest) = CONFTEST.as_ref().and_then(|re| re.captures(&n.file_path)) {
        let dir = &conftest[1];
        return dir.is_empty() || file_path.starts_with(&format!("{dir}/"));
    }
    is_fixture()
        && plugged()
            .iter()
            .any(|m| n.file_path == *m || n.file_path.ends_with(&format!("/{m}")))
}
