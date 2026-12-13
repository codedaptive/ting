//! The Python walker configuration, fork 4fdda779 languages/python.ts:4-87 (`pythonExtractor`). Stateless; each
//! file gets its own walker context.

/// Python's tree-sitter walker: its grammar mappings, hooks and metadata are in python_language.rs,
/// python_hooks.rs and python_metadata.rs.
#[derive(Default)]
pub struct PythonExtractor;
