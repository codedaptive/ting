//! Which kind of Python module-level definition a lookup wants.

/// A class or a module-level function (fork `kind: 'class' | 'function'`, name-matcher.ts:28352 and :28387).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PythonDefKind {
    Class,
    Function,
}
