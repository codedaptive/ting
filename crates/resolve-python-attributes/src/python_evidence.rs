//! What one Python statement says an attribute holds.

/// One usable piece of evidence of what an attribute holds (fork `PythonAttrEvidence` and `PythonEvidence`,
/// name-matcher.ts:27889-27903); the fork's `null` (nothing usable) is `None` where an `Option` carries one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PythonEvidence {
    /// A type the statement names. `class_level`: assigned in the class body (`author = ForeignKey(Author)`), where
    /// a framework's descriptor may hand instances something else.
    Type { name: String, class_level: bool },
    /// A call to a non-class (`make_client()`, `Client.from_env()`, `await connect()`), typed by what it returns.
    Factory { callee: String, awaited: bool },
    /// Either of two values (`A if c else B`): evidence only when both arms agree.
    Arms(Box<PythonEvidence>, Box<PythonEvidence>),
    /// A builtin value or container.
    Runtime,
}
