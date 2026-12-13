//! One statement-level line of a Python `def` body.

/// One statement-level line of a `def` body (fork `pythonDefStatements`' body entry, name-matcher.ts:28132): its
/// 1-based line number, its statements (strings blanked, split on `;`), and the name of the nested `def` or `class`
/// whose header the line is (its statements then empty).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PythonDefStatement {
    pub line: usize,
    pub statements: Vec<String>,
    pub nested: Option<String>,
}
