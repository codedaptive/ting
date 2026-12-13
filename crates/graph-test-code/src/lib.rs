//! Whether a symbol is test code: the fork's test-code.ts and dead-code.ts `isTestScope` (4fdda779).

mod in_cfg_test_module;
mod is_test_code;
mod is_test_scope;
pub use in_cfg_test_module::in_cfg_test_module;
pub use is_test_code::is_test_code;
pub use is_test_scope::is_test_scope;
