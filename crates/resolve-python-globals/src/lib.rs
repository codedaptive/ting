//! Python globals for reference resolution.

mod external_writes;
mod global_target;
mod is_python_module_global;
mod python_constructor_call;
mod python_derives_from;
mod python_external_writes;
mod python_global_classes;
mod python_global_members;
mod python_global_receiver_target;
mod python_global_write;
mod python_own_global_writes;

pub use global_target::GlobalTarget;
pub use python_derives_from::python_derives_from;
pub use python_global_receiver_target::python_global_receiver_target;
