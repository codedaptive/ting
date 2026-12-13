//! Install Ting and uninstall the items its manifest records.

mod install_command;
mod uninstall_command;

pub use install_command::install_command;
pub use uninstall_command::uninstall_command;
