mod deadline_index_facts;
#[cfg(test)]
mod deadline_index_facts_tests;
mod incomplete_index;
#[cfg(test)]
mod incomplete_index_tests;
mod stack_index_state;
#[cfg(test)]
mod stack_index_state_tests;
mod open_failure;
mod index_facts_header;
#[cfg(test)]
mod index_facts_header_tests;
mod index_facts_json;
#[cfg(test)]
mod index_facts_json_tests;
mod lineage_json;
#[cfg(test)]
mod lineage_json_tests;
mod retry_while_busy;
#[cfg(test)]
mod retry_while_busy_tests;
mod spawn_status_open;
mod status_lineage_of;
#[cfg(test)]
mod status_lineage_of_tests;
mod render_stale_layer;
mod report_stale_layer;
#[cfg(test)]
mod report_stale_layer_tests;
mod unread_if_busy;
#[cfg(test)]
mod unread_if_busy_tests;
mod report_unread;
#[cfg(test)]
mod report_unread_tests;
mod waiting_count;
#[cfg(test)]
mod waiting_count_tests;
mod finish_report;
mod write_build_line;
mod write_format_line;
#[cfg(test)]
mod write_format_line_tests;
#[cfg(test)]
mod render_stale_layer_tests;
mod write_answer;
mod read_facts;
mod status_fault;
#[cfg(test)]
mod status_fault_tests;
mod collect_deferred_parts;
#[cfg(test)]
mod collect_deferred_parts_tests;
mod read_deferred_parts;
mod count_changes_part;
#[cfg(test)]
mod count_changes_part_tests;
mod skips_change_count;
#[cfg(test)]
mod skips_change_count_tests;
mod status_part;
mod with_build_facts;
mod sidecar_presence;
mod status_project_sidecar_presence;
mod with_sidecar_presence;
#[cfg(test)]
mod with_sidecar_presence_tests;
mod status_args;
mod status_facts;
mod status_facts_add_read_parts;
#[cfg(test)]
mod status_facts_add_read_parts_tests;
mod status_facts_collect_lineage;
#[cfg(test)]
mod status_facts_collect_lineage_tests;
mod status_facts_partial;
#[cfg(test)]
mod status_facts_partial_tests;
mod status_facts_unread_message;
#[cfg(test)]
mod status_facts_unread_message_tests;
mod status_facts_write_lineage;
#[cfg(test)]
mod status_facts_write_lineage_tests;
mod parse_status_args;
mod read_status_facts;
mod with_index_facts;
mod render_status_text;
mod render_status_json;
mod not_initialized_json;
mod render_not_initialized;
mod render_pending_index;
mod render_unread_index;
#[cfg(test)]
mod render_unread_index_tests;
#[cfg(test)]
mod render_pending_index_tests;
mod render_index_sync;
#[cfg(test)]
mod render_index_sync_tests;
mod render_layer_build;
#[cfg(test)]
mod render_layer_build_tests;
mod status_asks_for_json;
#[cfg(test)]
mod status_asks_for_json_tests;
mod status_metadata_read;
mod open_projects_status_metadata_read;
mod status_cli_command;
mod status_command;
mod log_message;
mod backend_label;

pub use status_cli_command::StatusCliCommand;
pub use status_command::status_command;
pub use status_lineage_of::status_lineage_of;

#[cfg(test)]
mod log_message_tests;
#[cfg(test)]
mod backend_label_tests;
#[cfg(test)]
mod parse_status_args_tests;
#[cfg(test)]
mod render_status_text_tests;
#[cfg(test)]
mod render_status_json_tests;
#[cfg(test)]
mod with_index_facts_tests;
#[cfg(test)]
mod render_not_initialized_tests;
#[cfg(test)]
mod status_command_tests;
#[cfg(test)]
mod read_status_facts_tests;
#[cfg(test)]
mod status_cli_command_tests;
#[cfg(test)]
mod status_part_tests;
#[cfg(test)]
mod with_build_facts_tests;
