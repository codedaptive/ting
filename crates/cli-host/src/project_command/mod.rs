mod format_project_list;
mod parse_project_args;
mod project_args;
mod project_command;
mod project_help;
mod run_project_list;
mod run_project_register;
mod run_project_remove;
pub use project_command::project_command;

#[cfg(test)]
mod format_project_list_tests;
#[cfg(test)]
mod parse_project_args_tests;
#[cfg(test)]
mod project_command_tests;
#[cfg(test)]
mod project_help_tests;
#[cfg(test)]
mod run_project_list_tests;
#[cfg(test)]
mod run_project_register_tests;
#[cfg(test)]
mod run_project_remove_tests;
