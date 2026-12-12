mod choose_harnesses;
mod content_digest;
mod create_dirs;
mod detect_harnesses;
mod file_has_digest;
mod find_on_path;
mod grok_entry;
mod grok_entry_list;
mod harness;
mod harness_from_id;
mod harness_http_headers;
mod harness_id;
mod harness_mcp_path;
mod harness_skill_path;
mod http_port;
mod http_server;
mod install_command;
mod install_env;
mod install_env_from_process;
mod install_harness;
mod install_location;
mod install_manifest;
mod install_mode;
mod install_options;
mod install_system;
mod is_link_to;
mod item_kind;
mod item_kind_name;
mod json_mcp_entry;
mod load_manifest;
mod manifest_item;
mod manifest_item_new;
mod mcp_wiring;
mod mcp_wiring_of_item;
mod package_manager_prefix;
mod package_manager_prefix_among;
mod parse_install_args;
mod parse_uninstall_args;
mod pick_harnesses;
mod pick_mode;
mod place_binary;
mod prefix_match;
mod process_install_system;
mod record_item;
mod recorded_item;
mod remove_grok_mcp;
mod remove_item;
mod remove_mcp_entry;
mod retire_unplaced_items;
mod save_manifest;
mod server_state_dir;
mod service;
mod toml_mcp_entry;
mod uninstall_command;
mod uninstall_options;
mod wire_grok_mcp;
mod wire_harnesses;
mod wire_json_mcp;
mod wire_toml_mcp;
mod write_skill;
pub use install_command::install_command;
pub use install_env::InstallEnv;
pub use install_system::InstallSystem;
pub use uninstall_command::uninstall_command;
#[cfg(test)]
mod content_digest_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod fake_install_system;
#[cfg(test)]
mod parse_install_args_tests;
#[cfg(test)]
mod package_manager_prefix_tests;
#[cfg(test)]
mod package_manager_prefix_among_tests;
#[cfg(test)]
mod prefix_match_tests;
#[cfg(test)]
mod file_has_digest_tests;
#[cfg(test)]
mod find_on_path_tests;
#[cfg(test)]
mod grok_entry_list_tests;
#[cfg(test)]
mod wire_grok_mcp_tests;
#[cfg(test)]
mod remove_grok_mcp_tests;
#[cfg(test)]
mod detect_harnesses_tests;
#[cfg(test)]
mod pick_harnesses_tests;
#[cfg(test)]
mod pick_mode_tests;
#[cfg(test)]
mod install_command_tests;
#[cfg(test)]
mod uninstall_command_tests;
#[cfg(test)]
mod choose_harnesses_tests;
#[cfg(test)]
mod create_dirs_tests;
#[cfg(test)]
mod harness_from_id_tests;
#[cfg(test)]
mod harness_http_headers_tests;
#[cfg(test)]
mod harness_id_tests;
#[cfg(test)]
mod harness_mcp_path_tests;
#[cfg(test)]
mod harness_skill_path_tests;
#[cfg(test)]
mod http_port_tests;
#[cfg(test)]
mod http_server_tests;
#[cfg(test)]
mod mcp_wiring_of_item_tests;
#[cfg(test)]
mod install_env_from_process_tests;
#[cfg(test)]
mod install_harness_tests;
#[cfg(test)]
mod is_link_to_tests;
#[cfg(test)]
mod item_kind_name_tests;
#[cfg(test)]
mod load_manifest_tests;
#[cfg(test)]
mod manifest_item_new_tests;
#[cfg(test)]
mod parse_uninstall_args_tests;
#[cfg(test)]
mod place_binary_tests;
#[cfg(test)]
mod process_install_system_tests;
#[cfg(test)]
mod record_item_tests;
#[cfg(test)]
mod recorded_item_tests;
#[cfg(test)]
mod remove_item_tests;
#[cfg(test)]
mod remove_mcp_entry_tests;
#[cfg(test)]
mod retire_unplaced_items_tests;
#[cfg(test)]
mod save_manifest_tests;
#[cfg(test)]
mod server_state_dir_tests;
#[cfg(test)]
mod wire_harnesses_tests;
#[cfg(test)]
mod wire_json_mcp_tests;
#[cfg(test)]
mod wire_toml_mcp_tests;
#[cfg(test)]
mod write_skill_tests;
