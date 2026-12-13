//! How the code around a Python reference binds its receiver. The file is named `_enum` because
//! `python_receiver_binding.rs` holds the function of the same name.

/// How the code around a dotted Python reference binds its receiver (fork `PythonReceiverBinding`,
/// name-matcher.ts:740-764).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PythonReceiverBinding {
    /// Nothing nearer binds it, or the function declares it `global`: the file's own import is what is read.
    Module,
    /// The calling function, one enclosing it, or the reference's own statement binds it some other way.
    Local,
    /// A function-local `from source import exported_name [as name]`, the one import binding it there.
    Import {
        /// The module as written, relative dots kept (`pkg`, `..pkg`).
        source: String,
        /// The imported name.
        exported_name: String,
    },
    /// A function-local `import module as name`, or `import name` / `import name.sub` (which bind the top-level
    /// `name`, so `module` is `name`).
    Namespace {
        /// The dotted module.
        module: String,
    },
}
