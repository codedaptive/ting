use ::shared::NodeKind;

/// What the main visitor does with a node after a declaration handler returns.
pub enum DispatchOutcome {
    /// Visit the node's named children with the main visitor.
    ContinueChildren,
    /// The handler walked everything it owns: no child walk and no capture scan.
    Stop,
    /// One capture-only scan of the node that skips the supplied executed roots, then no child walk.
    StopAfterCapture { walked: WalkedSyntaxIds },
}

/// One frame per main-visitor hook call (f2b04c92 tree-sitter.ts:1558-1577, 2232-2252). A handled node's
/// fallback scan skips these roots; a declined node discards them.
#[derive(Default)]
pub struct HookCaptureFrame {
    pub walked: WalkedSyntaxIds,
}

/// Native `tree_sitter::Node::id()` values of subtree roots already walked as executable code. Local to one
/// parse tree; a capture scan stops at these roots so their callbacks are not captured again under the parent.
pub type WalkedSyntaxIds = std::collections::HashSet<usize>;

/// Kept apart so a method-classified property never picks up C# accessor-body handling.
pub enum MemberForm {
    MethodClassifiedProperty,
    PropertyDeclaration,
    FieldDeclaration,
}

/// `Option<ImportInfo>` cannot tell an absent hook from one that declined, and their fallbacks differ
/// (f2b04c92 tree-sitter.ts:4768-4839).
pub enum ImportHookOutcome {
    Absent,
    Declined,
    Handled(ImportInfo),
}

/// The common import hook result; `handled_refs` suppresses the common module reference when the hook owns it.
pub struct ImportInfo {
    pub module_name: String,
    pub signature: String,
    pub handled_refs: bool,
}

/// Non-AST configuration of the shared dispatcher.
#[derive(Default)]
pub struct WalkerOptions {
    pub methods_are_top_level: bool,
    pub skip_bodiless_class: bool,
    pub allow_bodiless_struct: bool,
    pub interface_kind: Option<NodeKind>,
    pub extra_class_types: &'static [&'static str],
    pub docstring_step_over: &'static [&'static str],
    pub signature_as_written: bool,
    pub docstring_skips_trailing_comments: bool,
    pub docstring_skips_detached_comments: bool,
    pub docstring_skips_directives: bool,
    pub decorator_step_over: &'static [&'static str],
}
