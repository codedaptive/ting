//! One write of a class to a Python module global.

/// A type a module global is given, and the file whose imports name it (fork `{ type, file }`,
/// name-matcher.ts:1145).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PythonGlobalWrite {
    /// The class as written: an annotation or a constructor's callee (`Backend`, `pkg.Backend`).
    pub(crate) r#type: String,
    /// The file that writes it.
    pub(crate) file: String,
}
