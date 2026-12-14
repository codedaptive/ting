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
