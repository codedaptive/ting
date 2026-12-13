//! The VB.NET extractor (the fork's `src/extraction/languages/vbnet.ts`) on the shared native tree-sitter walker,
//! with the walker's VB.NET call and member-read branches as its hooks.

mod has_modifier;
mod is_vb_non_type_receiver;
mod is_vb_split_new;
mod vb_receiver_path;
mod vb_with_target;
mod vbnet_call_name;
mod vbnet_extractor;
mod vbnet_hooks;
mod vbnet_import;
mod vbnet_language;
mod vbnet_member_read;
mod vbnet_metadata;
mod vbnet_return_type;
mod visit_vbnet_member;
use has_modifier::has_modifier;
use is_vb_non_type_receiver::is_vb_non_type_receiver;
use is_vb_split_new::is_vb_split_new;
use vb_receiver_path::vb_receiver_path;
use vb_with_target::vb_with_target;
use vbnet_call_name::vbnet_call_name;
pub use vbnet_extractor::VbnetExtractor;
use vbnet_import::vbnet_import;
use vbnet_member_read::vbnet_member_read;
use vbnet_return_type::vbnet_return_type;
use visit_vbnet_member::visit_vbnet_member;
