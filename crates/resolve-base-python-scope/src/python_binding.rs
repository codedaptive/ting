//! How one Python statement binds a name.

/// How one line binds a name (fork `PythonBinding`, name-matcher.ts:558-563).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PythonBinding {
    /// `global name`: the scope writes the module global.
    Global,
    /// A plain `name = value`, `name: T = value` or bare `name: T`.
    Assign {
        /// The annotated type as written (`T`, `pkg.T`), quotes dropped; `None` when the target has no annotation.
        r#type: Option<String>,
        /// The assigned value, trimmed; empty for a bare annotation.
        value: String,
        /// The 0-based index of the line the statement starts on.
        line: usize,
    },
    /// An import that binds the name, keyed `<module>:<name>` for `from module import name [as alias]` and
    /// `<module>:*` for `import module [as alias]`.
    Import {
        /// The source the name is bound to.
        key: String,
    },
    /// Any other binding: a loop, `as`, a lambda parameter, the walrus, `del`, `nonlocal`, a `case` pattern, a
    /// star import, or a target that is not the name alone.
    Other,
}
