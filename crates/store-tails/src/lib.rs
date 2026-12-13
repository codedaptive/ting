//! The tails a failed unresolved reference is parked under (`unresolved_refs.name_tail`), as CodeGraph's
//! `src/db/reference-tail.ts` computes them, and the member tail the store keeps beside each reference
//! (`unresolved_refs.member_tail`) for the retry of a member reference parked under its module.

mod file_name_stem;
mod import_path_keys;
mod member_tail;
mod module_reference_keys;
mod module_tail;
mod path_stem;
mod reference_name_tail;
pub use import_path_keys::import_path_keys;
pub use member_tail::member_tail;
pub use module_reference_keys::module_reference_keys;
pub use module_tail::module_tail;
pub use reference_name_tail::reference_name_tail;
