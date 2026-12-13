//! State and services available to language hooks during a walk.
#[macro_use]
extern crate kernel;
mod create_node_with_target;
mod flush_fn_refs;
mod flush_value_refs;
mod language_extractor;
mod language_hooks;
mod metadata_hooks;
mod passes;
mod visit_parameter_defaults;
pub use braces::CppBraceState;
pub(crate) use candidates::DependencyState;
pub(crate) use candidates::FnRefCandidate;
pub(crate) use candidates::ValueRefScope;
pub use control::DispatchOutcome;
pub use control::HookCaptureFrame;
pub use control::ImportHookOutcome;
pub use control::ImportInfo;
pub use control::MemberForm;
pub use control::WalkedSyntaxIds;
pub use control::WalkerOptions;
pub use extractor_context::ExtractorContext;
pub use extractor_context::NodeExtra;
pub use identity::ExtractedNodeIndex;
pub use language_extractor::LanguageExtractor;
pub use language_hooks::LanguageHooks;
pub use metadata_hooks::MetadataHooks;
pub use objects::is_owned_object_kind;
pub use objects::owned_member;

pub use pascal::PascalRead;
pub use pascal::PascalScope;
pub use pascal::PascalTextRoutine;
pub(crate) use pascal::PascalWalkState;
pub use passes::Passes;
mod annotations;
mod braces;
mod candidates;
mod capture_fn_refs;
mod control;
mod identity;
mod imports;
mod objects;
mod pascal;
mod scopes;

mod extractor_context;
