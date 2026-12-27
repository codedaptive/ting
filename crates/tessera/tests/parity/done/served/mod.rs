//! Done 7, the CLI answers through the server: every command in commands.tsv runs plain and then under
//! deny-ccting.sb, a profile that denies the CLI process the fixture's `.ccting`, and each is judged against
//! rule 39 (every command asks the one server), beside a control proving the profile denies the index.
mod command_class;
mod command_row;
mod command_words;
mod command_words_tests;
mod judge_command;
mod judge_control;
mod judge_routing;
mod read_commands;
mod routing_evidence;
mod run_done_7;
mod side_run;

pub use command_class::CommandClass;
pub use command_row::CommandRow;
pub use command_words::command_words;
pub use judge_command::judge_command;
pub use judge_control::judge_control;
pub use judge_routing::judge_routing;
pub use read_commands::read_commands;
pub use routing_evidence::RoutingEvidence;
pub use side_run::SideRun;
