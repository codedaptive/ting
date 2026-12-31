//! Uninstall still removes recorded login services. Only test fixtures create them.

mod launchd_domain;
#[cfg(test)]
mod launchd_plist;
#[cfg(test)]
mod register_service;
mod remove_service;
#[cfg(test)]
mod service_env;
mod service_label;
mod service_manager;
mod service_manager_for_os;
#[cfg(test)]
mod service_path;
#[cfg(test)]
mod systemd_unit;
mod systemd_unit_name;
#[cfg(test)]
pub(crate) use register_service::register_service;
pub(crate) use remove_service::remove_service;
pub(crate) use service_manager::ServiceManager;
#[cfg(test)]
pub(crate) use service_path::service_path;
#[cfg(test)]
mod launchd_domain_tests;
#[cfg(test)]
mod launchd_plist_tests;
#[cfg(test)]
mod register_service_tests;
#[cfg(test)]
mod remove_service_tests;
#[cfg(test)]
mod service_env_tests;
#[cfg(test)]
mod service_manager_for_os_tests;
#[cfg(test)]
mod service_path_tests;
#[cfg(test)]
mod systemd_unit_tests;
