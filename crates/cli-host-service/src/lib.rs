//! Register and remove the per-user login service.

mod launchd_domain;
mod launchd_plist;
mod register_service;
mod remove_service;
mod service_env;
mod service_label;
mod service_manager;
mod service_manager_for_os;
mod service_path;
mod systemd_unit;
mod systemd_unit_name;

pub use register_service::register_service;
pub use remove_service::remove_service;
pub use service_manager::ServiceManager;
pub use service_path::service_path;
