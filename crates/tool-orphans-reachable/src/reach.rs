//! The rules of Xiu's B2 `reachable` (server spec rule 60), over orphans' own: `find_reach` gives a
//! symbol's `Reach`, its `by` entries (`ReachUse`, each `use_kind`), and `from_outside` as judged for the asker's
//! `FolderShape`.

mod crosses_unit;
mod find_reach;
mod folder_shape;
mod from_outside;
mod member_use;
mod named_use;
mod no_caller_rules;
mod reach_type;
mod reach_use;
mod reach_use_of;
mod use_kind;
pub use find_reach::find_reach;
pub use folder_shape::FolderShape;
pub use from_outside::from_outside;
pub use reach_type::Reach;
pub use reach_use::ReachUse;
pub use use_kind::use_kind;
