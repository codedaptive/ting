use crate::context::{CppBraceState, HookCaptureFrame, LanguageExtractor};
use ::kernel::ids::NodeIdAllocator;
use extract_base_context::WalkState;
use std::ops::{Deref, DerefMut};
use std::collections::HashMap;

/// State shared by the walker and language hooks for a single file.
pub struct NativeWalker<'a> {
    pub(crate) state: WalkState<'a>,
    pub(crate) source_as_written: &'a str,
    pub(crate) extractor: &'a dyn LanguageExtractor,
    /// The extraction's `updated_at` stamp, supplied by the caller, for every node the walk creates.
    pub(crate) updated_at: i64,
    /// The extraction's `CCTING_VALUE_REFS` switch, supplied by the caller; off means no same-file value references.
    pub(crate) value_refs: bool,
    pub(crate) ids: NodeIdAllocator,
    pub(crate) line_starts: Vec<usize>,
    pub(crate) dependencies: crate::context::DependencyState,
    /// One frame per active main-visitor hook call, innermost last; `walk_initializer` records its root here.
    pub(crate) hook_frames: Vec<HookCaptureFrame>,
    /// Memo for `owned_object_value`'s per-file gate: the minified-content scan reads the whole source.
    pub(crate) owns_objects: std::cell::OnceCell<bool>,
    /// C++ namespaces around the walk, outermost first; they lead every qualified name (tree-sitter.ts:2205-2225).
    pub(crate) namespace_prefix: Vec<String>,
    /// Owner ID to the qualified name that replaces the scope before it: a written scope or an object path.
    pub(crate) object_path_owners: HashMap<String, String>,
    /// Rust struct, union, enum or class declaration start byte (a UTF-8 byte of `source`, through the layer) to its extracted ID, for AST-scope impl lookup.
    pub(crate) rust_type_ids: HashMap<usize, String>,
    /// The re-export as-written verdict, asked at most once per file and only for a changed source.
    pub(crate) re_exports_as_written: Option<bool>,
    /// Import nodes minted by re-exports: they are not symbols for the parse-error warning.
    pub(crate) re_export_imports: usize,
    /// Visit a class, struct, union or enum defined in a variable declaration's type before the variables:
    /// enabled for C and Objective-C, and for C++ on a clean tree or one walked in brace scopes.
    pub(crate) walk_declared_types: bool,
    /// Set only for a C++ tree with errors whose source braces balance: the walk then takes namespaces and
    /// enclosing classes from the braces (tree-sitter.ts:1015-1017, 1498-1556).
    pub(crate) cpp_brace: Option<CppBraceState>,
    /// The Pascal walk's routine scopes, method index and pending name reads; empty for every other language.
    pub(crate) pascal: crate::context::PascalWalkState,
}

impl<'a> Deref for NativeWalker<'a> {
    type Target = WalkState<'a>;

    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl DerefMut for NativeWalker<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}
