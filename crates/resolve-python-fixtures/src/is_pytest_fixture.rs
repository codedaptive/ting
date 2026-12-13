//! Whether a Python function is a pytest fixture.

use std::sync::LazyLock;

use ::regex::Regex;
use shared_model::Node;

/// Fork `(?:^|\.)fixture\b` (name-matcher.ts:4691), `\b` ASCII as in JavaScript.
static FIXTURE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?:^|\.)fixture(?-u:\b)").ok());

/// Whether `n` is a pytest fixture (fork `isPytestFixture`, name-matcher.ts:4690-4693): anything a `conftest.py`
/// defines, a node whose kept decorators name `fixture` or `pkg.fixture`, or, when `decorated`, a function written
/// under such a decorator (`is_decorated_fixture`). `decorated` is asked only when neither of the others holds.
pub(crate) fn is_pytest_fixture(n: &Node, decorated: impl FnOnce() -> bool) -> bool {
    n.file_path == "conftest.py"
        || n.file_path.ends_with("/conftest.py")
        || n.decorators
            .iter()
            .flatten()
            .any(|d| FIXTURE.as_ref().is_some_and(|re| re.is_match(d)))
        || decorated()
}
