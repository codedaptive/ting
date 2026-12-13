//! Vbnet binding for reference resolution.

mod is_vb_shared_member;
mod vb_bcl_instance_methods;
mod vb_code_window;
mod vb_declared_return_type;
mod vb_extension;
mod vb_extension_of;
mod vb_local_binding;
mod vb_may_extend;
mod vb_member_declared_type;
mod vb_names_without_running;
mod vb_scope_start_line;
mod vb_takes_no_arguments;

pub use is_vb_shared_member::is_vb_shared_member;
pub use vb_bcl_instance_methods::vb_bcl_instance_methods;
pub use vb_declared_return_type::vb_declared_return_type;
pub use vb_extension::VbExtension;
pub use vb_extension_of::vb_extension_of;
pub use vb_local_binding::vb_local_binding;
pub use vb_may_extend::vb_may_extend;
pub use vb_member_declared_type::vb_member_declared_type;
pub use vb_names_without_running::vb_names_without_running;
pub use vb_takes_no_arguments::vb_takes_no_arguments;
