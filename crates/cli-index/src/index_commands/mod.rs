//! Finite index maintenance commands: local refusals and checks, then a request to the machine server's builder.

mod index_maintenance_command;
pub use index_maintenance_command::index_maintenance_command;
mod init_data_dir_notice;
use init_data_dir_notice::init_data_dir_notice;
mod foreign_db_remedy;
use foreign_db_remedy::foreign_db_remedy;
mod run_init;
use run_init::run_init;
mod run_index;
use run_index::run_index;
mod run_sync;
use run_sync::run_sync;
mod report_sync_answer;
use report_sync_answer::report_sync_answer;
mod answer_sync_reply;
use answer_sync_reply::answer_sync_reply;
mod print_sync_result;
use print_sync_result::print_sync_result;
mod run_uninit;
use run_uninit::run_uninit;
mod uninit_target;
pub(crate) use uninit_target::UninitTarget;
mod uninit_target_of;
pub(crate) use uninit_target_of::uninit_target_of;
#[cfg(test)] mod uninit_target_of_tests;
#[cfg(test)]
mod init_data_dir_notice_tests;
#[cfg(test)]
mod index_maintenance_command_tests;
#[cfg(test)]
mod foreign_db_remedy_tests;
#[cfg(test)]
mod run_init_tests;
#[cfg(test)]
mod run_index_tests;
#[cfg(test)]
mod run_sync_tests;
#[cfg(test)]
mod report_sync_answer_tests;
#[cfg(test)]
mod answer_sync_reply_tests;
#[cfg(test)]
mod print_sync_result_tests;
#[cfg(test)]
mod run_uninit_tests;
mod index_command_help;
use index_command_help::index_command_help;
#[cfg(test)]
mod index_command_help_tests;
mod offer_watch_fallback;
use offer_watch_fallback::offer_watch_fallback;
#[cfg(test)]
mod offer_watch_fallback_tests;
mod offer_index_ignored_repos;
use offer_index_ignored_repos::offer_index_ignored_repos;
mod offer_for_repos;
use offer_for_repos::offer_for_repos;
#[cfg(test)]
mod offer_for_repos_tests;
mod reindex_build;
use reindex_build::reindex_build;
mod request_index_build;
use request_index_build::request_index_build;
