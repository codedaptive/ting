use shared_model::NodeKind;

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
