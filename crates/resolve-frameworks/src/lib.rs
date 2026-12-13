//! Frameworks for reference resolution.

mod applicable_frameworks;
mod extract_frameworks;
mod framework_registry;
mod framework_registry_all;
mod framework_registry_default;
mod framework_registry_detect;
mod framework_registry_get;
mod framework_registry_register;
mod resolving_frameworks;

pub use applicable_frameworks::applicable_frameworks;
pub use extract_frameworks::extract_frameworks;
pub use framework_registry::FrameworkRegistry;
pub use resolving_frameworks::resolving_frameworks;
