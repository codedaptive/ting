//! Written receiver for reference resolution.

mod bare_call_receiver;
mod is_browser_host_global;
mod is_collapsed_self_recursion;
mod is_js_global_self;
mod uses_name_only_as_receiver;
mod written_receiver;

pub use bare_call_receiver::bare_call_receiver;
pub use is_browser_host_global::is_browser_host_global;
pub use is_collapsed_self_recursion::is_collapsed_self_recursion;
pub use written_receiver::WrittenReceiver;
