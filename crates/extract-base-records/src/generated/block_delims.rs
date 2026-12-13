//! `BLOCK_DELIMS`: the block comments a header marker may sit inside.

/// Block-comment openers and closers, so a marker on an unprefixed line inside a block (or a Python module
/// docstring) still counts. Deliberately naive: only a file's first few dozen lines are read.
pub(super) const BLOCK_DELIMS: [(&str, &str); 6] = [
    ("/*", "*/"),
    ("<!--", "-->"),
    ("\"\"\"", "\"\"\""),
    ("'''", "'''"),
    ("=begin", "=end"),
    ("<#", "#>"),
];
