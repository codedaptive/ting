//! Dart memo for reference resolution.

mod dart_memo;
mod dart_memo_clear;

pub use dart_memo::DartMemo;
mod scope;
pub use scope::Scope;
mod dart_file_scopes;
pub use dart_file_scopes::DartFileScopes;
mod dart_chain_memo;
pub use dart_chain_memo::DartChainMemo;
mod dart_code;
pub use dart_code::DartCode;
mod dart_extension_owner;
pub use dart_extension_owner::DartExtensionOwner;
