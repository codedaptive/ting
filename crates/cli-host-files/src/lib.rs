//! Place the executable and skill and remove owned items.

mod is_link_to;
mod package_manager_prefix;
mod place_binary;
mod remove_item;
mod remove_mcp_entry;
mod retire_unplaced_items;
mod write_skill;

pub use place_binary::place_binary;
pub use remove_item::remove_item;
pub use retire_unplaced_items::retire_unplaced_items;
pub use write_skill::write_skill;
