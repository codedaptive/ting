//! The index-currency check run before any symbol is counted (fork orphans/freshness.ts). The diff runs from the
//! merge base to the working tree, and the index must describe that same working tree for its symbols and line
//! ranges to agree with the diff: a changed file whose content on disk hashes differently from its record fails
//! the run. `unsynced_files` is the rule over three lookups; `check_index_currency` wires it to the store and the
//! disk.

mod check_index_currency;
mod currency_failure;
mod is_inside_root;
mod unsynced_files;
pub use check_index_currency::check_index_currency;
pub use currency_failure::currency_failure;
pub use is_inside_root::is_inside_root;
pub use unsynced_files::unsynced_files;
