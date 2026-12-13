//! `PhpAncestry`: the qualified names a PHP type set reaches up its hierarchy.

use std::collections::HashSet;

/// The qualified names a PHP type set reaches, the starting ones included, and whether the walk met a name the
/// project declares no PHP type for (it left the repository: PHPUnit's `TestCase`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct PhpAncestry {
    pub qns: HashSet<String>,
    pub leaves_repo: bool,
}
