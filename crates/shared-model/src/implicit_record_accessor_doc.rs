//! `IMPLICIT_RECORD_ACCESSOR_DOC`: the docstring both engines give a Java record's implicit component accessor.

/// The docstring the extractor gives a Java record's implicit component accessor (kernel `java.rs`). The resolver
/// reaches one only through what types its receiver, never by a name-only guess.
pub const IMPLICIT_RECORD_ACCESSOR_DOC: &str = "Implicit record component accessor";
