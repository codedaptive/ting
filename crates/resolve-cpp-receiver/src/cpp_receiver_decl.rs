//! `CppReceiverDecl`: what C++ receiver inference read from a receiver's declaration.

/// A C++ receiver's declaration as receiver inference reads it (fork `CppReceiverDeclaration`,
/// name-matcher.ts:18025-18068).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CppReceiverDecl {
    /// The declared type as `cpp_declarator_type` gives it (`argparse::ArgumentParser`); `auto` for an `auto` one.
    pub(crate) written: String,
    /// The receiver is declared through a `*` (`Table* t`).
    pub(crate) pointer: bool,
    /// The qualified scope the type is written in: the caller's for a local or parameter, `""` for a file-level
    /// caller, the declaring class's for a data member.
    pub(crate) scope: String,
    /// The node C++ lookup starts from: the caller, or the class for a data member.
    pub(crate) holder_id: String,
    /// An `auto` declaration's initializer after its `=`, trimmed and without the `;`; `None` for any other.
    pub(crate) initializer: Option<String>,
    /// The declaration is the calling function's own or a member of its class (fork `isCppCallersDeclaration`,
    /// name-matcher.ts:18121-18136).
    pub(crate) callers: bool,
}
