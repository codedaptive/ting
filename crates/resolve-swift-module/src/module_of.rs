//! `ModuleOf`: a file's SwiftPM module.

/// A file's module: `id` decides sameness, `name` is what an import must name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleOf {
    /// The module directory.
    pub id: String,
    /// The c99name of that directory (`swift_module_name`).
    pub name: String,
}
