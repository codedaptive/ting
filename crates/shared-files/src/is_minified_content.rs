//! `is_minified_content`: a minified or bundled script that is not named so. Shared because extract (the `generated`
//! flag of a file record) and resolve (names in a bundle are mangled, so cross-file matches are dropped) both read it.

use std::sync::LazyLock;

use regex::Regex;

/// Scripts a bundler or minifier writes as a few enormous lines (any case).
const MINIFIABLE_SCRIPT: [&str; 3] = [".js", ".mjs", ".cjs"];

/// The loader every webpack bundle defines for its modules.
static WEBPACK_RUNTIME: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)function __webpack_require__\s*\(").ok());

/// A line this long (in UTF-16 units) is not written by hand.
const MINIFIED_LINE_CHARS: usize = 1000;

/// The fork's `isMinifiedContent`: a `.js`/`.mjs`/`.cjs` file of at least 4000 UTF-16 units that is a webpack build,
/// or whose lines of 1000 units or more hold at least half its text, at least 3% of it `;{}(),`. That rules out one
/// long string literal (a base64 fixture) in an ordinary file. A vendored bundle's one-letter functions otherwise top
/// the most-depended-on lists of the projects that vendor it.
pub fn is_minified_content(file_path: &str, content: &str) -> bool {
    let lower = file_path.to_lowercase();
    if !MINIFIABLE_SCRIPT.iter().any(|ext| lower.ends_with(ext)) {
        return false;
    }
    let units: Vec<u16> = content.encode_utf16().collect();
    if units.len() < 4 * MINIFIED_LINE_CHARS {
        return false;
    }
    if WEBPACK_RUNTIME.as_ref().is_some_and(|re| re.is_match(content)) {
        return true;
    }
    let (mut long, mut punctuation) = (0usize, 0usize);
    for line in units.split(|&unit| unit == u16::from(b'\n')) {
        if line.len() >= MINIFIED_LINE_CHARS {
            long += line.len();
            punctuation += line.iter().filter(|&&unit| b";{}(),".iter().any(|&p| unit == u16::from(p))).count();
        }
    }
    long as f64 >= units.len() as f64 * 0.5 && punctuation as f64 >= long as f64 * 0.03
}
