//! State and services available to language hooks during a walk.
mod create_node_with_target;
mod flush_fn_refs;
mod flush_value_refs;
mod visit_parameter_defaults;
pub use braces::CppBraceState;
pub(crate) use candidates::DependencyState;
pub(crate) use candidates::FnRefCandidate;
pub(crate) use candidates::ValueRefScope;
pub use control::DispatchOutcome;
pub use control::HookCaptureFrame;
pub use control::MemberForm;
pub use control::WalkedSyntaxIds;
pub use native_walker::NativeWalker;
pub use identity::ExtractedNodeIndex;
pub use objects::is_owned_object_kind;
pub use objects::owned_member;

pub use pascal::PascalRead;
pub use pascal::PascalScope;
pub use pascal::PascalTextRoutine;
pub(crate) use pascal::PascalWalkState;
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

mod native_walker;
mod services;
pub(crate) use extract_base_context::{ImportHookOutcome, ImportInfo, LanguageExtractor, LanguageHooks, MetadataHooks, NodeExtra, WalkerOptions};
