//! How a Python file spells an imported module.

/// The names a file spells one module by (fork `pythonModuleAliases`' result, name-matcher.ts:1198), each once in
/// import order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModuleAliases {
    /// Spellings whose import names exactly that module file.
    pub aliases: Vec<String>,
    /// Spellings whose import could also name another file sharing the module's dotted tail.
    pub ambiguous: Vec<String>,
}
