use std::sync::LazyLock;

use regex::Regex;

pub static TEST_PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i-u)(^|/)(tests?|specs?|__tests__)/|\.(test|spec)\.[cm]?[jt]sx?$|_test\.(go|py|rb)$",
    )
    .unwrap_or_else(|err| panic!("invalid test path regex: {err}"))
});
