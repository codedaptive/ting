//! `<program> botlink` (also invoked as `<program>-botLink`): mootx01's botLink for Ting (spec item 23). One
//! process per MCP operation (`ping`, `list`, `call`, `rpc`) against the one Ting server on this machine,
//! reached on its local socket (a named pipe on Windows) or, with `--http`, over MCP streamable HTTP on 127.0.0.1,
//! with exactly one JSON value on stdout, for agents that cannot hold an MCP connection.

mod bot_call;
mod bot_client_hello;
mod bot_exit;
mod bot_failure;
mod bot_frame;
mod bot_http;
mod bot_list;
mod bot_outcome;
mod bot_ping;
mod bot_reply_result;
mod bot_request;
mod bot_rpc;
mod bot_transport;
mod bot_verb;
pub mod botlink_argv;
pub mod botlink_command;
mod connect_bot_transport;
mod connect_http_transport;
mod http_session;
mod http_session_drop;
mod http_session_id_header;
mod is_tool_error;
mod local_http_url;
mod local_http_url_parse;
mod local_socket_address;
mod mcp_exchange;
mod other_version_refusal;
mod parse_bot_args;
mod parse_call_arguments;
mod reach_bot_server;
mod read_rpc_frame;
mod recorded_http_url;
mod socket_exchange;
pub use bot_call::bot_call;
pub use bot_client_hello::bot_client_hello;
pub use bot_exit::BotExit;
pub use bot_failure::bot_failure;
pub use bot_frame::bot_frame;
pub use bot_http::BotHttp;
pub use bot_list::bot_list;
pub use bot_outcome::BotOutcome;
pub use bot_ping::bot_ping;
pub use bot_reply_result::bot_reply_result;
pub use bot_request::BotRequest;
pub use bot_rpc::bot_rpc;
pub use bot_transport::BotTransport;
pub use bot_verb::BotVerb;
pub use botlink_argv::botlink_argv;
pub use botlink_command::botlink_command;
pub use connect_bot_transport::connect_bot_transport;
pub use connect_http_transport::connect_http_transport;
pub use is_tool_error::is_tool_error;
pub use local_http_url::LocalHttpUrl;
pub use local_socket_address::local_socket_address;
pub use other_version_refusal::other_version_refusal;
pub use parse_bot_args::parse_bot_args;
pub use parse_call_arguments::parse_call_arguments;
pub use reach_bot_server::{reach_bot_server, BotServer};
pub use read_rpc_frame::read_rpc_frame;
pub use recorded_http_url::recorded_http_url;
pub use socket_exchange::socket_exchange;
use http_session::HttpSession;
use mcp_exchange::mcp_exchange;
#[cfg(test)]
mod test_daemon;
#[cfg(test)]
mod test_transport;
#[cfg(test)]
mod bot_call_tests;
#[cfg(test)]
mod bot_client_hello_tests;
#[cfg(test)]
mod bot_exit_tests;
#[cfg(test)]
mod bot_failure_tests;
#[cfg(test)]
mod bot_frame_tests;
#[cfg(test)]
mod bot_list_tests;
#[cfg(test)]
mod bot_outcome_tests;
#[cfg(test)]
mod bot_ping_tests;
#[cfg(test)]
mod bot_reply_result_tests;
#[cfg(test)]
mod bot_rpc_tests;
#[cfg(test)]
mod bot_transport_tests;
#[cfg(test)]
mod bot_verb_tests;
#[cfg(test)]
mod botlink_argv_tests;
#[cfg(test)]
mod botlink_command_tests;
#[cfg(test)]
mod connect_bot_transport_tests;
#[cfg(test)]
mod connect_http_transport_tests;
#[cfg(test)]
mod is_tool_error_tests;
#[cfg(test)]
mod local_http_url_parse_tests;
#[cfg(test)]
mod local_socket_address_tests;
#[cfg(test)]
mod other_version_refusal_tests;
#[cfg(test)]
mod parse_bot_args_tests;
#[cfg(test)]
mod parse_call_arguments_tests;
#[cfg(test)]
mod reach_bot_server_tests;
#[cfg(test)]
mod read_rpc_frame_tests;
#[cfg(test)]
mod recorded_http_url_tests;
#[cfg(test)]
mod socket_exchange_tests;
