mod fold_path_case;
mod is_same_or_under;
mod native_real_path;
mod real_home;
mod resolved_path;
mod sensitive_directory_refusal;
mod sensitive_directory_refusal_with_home;
mod sensitive_home_trees;
mod sensitive_paths;
mod sensitive_system_paths;
mod strip_win32_namespace_prefix;
mod strip_win32_namespace_prefix_wide;
mod validate_project_path;
mod unsafe_index_root_reason;
mod validate_project_path_with_home;

pub use strip_win32_namespace_prefix::strip_win32_namespace_prefix;
pub use real_home::real_home;
pub use sensitive_directory_refusal::sensitive_directory_refusal;
pub use sensitive_directory_refusal_with_home::sensitive_directory_refusal_with_home;
pub use unsafe_index_root_reason::unsafe_index_root_reason;
pub use validate_project_path::validate_project_path;
pub use validate_project_path_with_home::validate_project_path_with_home;

#[cfg(test)]
mod fold_path_case_tests;
#[cfg(test)]
mod is_same_or_under_tests;
#[cfg(test)]
mod native_real_path_tests;
#[cfg(test)]
mod real_home_tests;
#[cfg(test)]
mod resolved_path_tests;
#[cfg(test)]
mod sensitive_home_trees_tests;
#[cfg(test)]
mod sensitive_paths_tests;
#[cfg(test)]
mod sensitive_system_paths_tests;
#[cfg(test)]
mod strip_win32_namespace_prefix_tests;
#[cfg(test)]
mod strip_win32_namespace_prefix_wide_tests;
#[cfg(test)]
mod sensitive_directory_refusal_tests;
#[cfg(test)]
mod sensitive_directory_refusal_with_home_tests;
#[cfg(test)]
mod validate_project_path_tests;
#[cfg(test)]
mod validate_project_path_with_home_tests;
#[cfg(test)]
mod unsafe_index_root_reason_tests;
