//! `ModulePath`: how other files name a file's items. The file is named `module_path_type` because the function
//! `module_path` holds `module_path.rs`.

/// A file's module path, as `module_path` answers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModulePath {
    /// Rust `crate::a::b` (a crate root's is `crate`); Python's dotted name, `pkg.mod`.
    pub module_path: String,
    /// The name other crates write for the file's crate (its `[lib]` name, else its package name with `-` as `_`);
    /// `None` outside a library's module tree, and for Python.
    pub crate_name: Option<String>,
    /// The file whose `mod` declaration makes the file a module; `None` for a crate root, and for Python.
    pub parent: Option<String>,
}
