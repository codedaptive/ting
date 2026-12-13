//! Connect to a local server over a socket or HTTP and close the session.

mod bot_client_hello;
pub mod botlink_command;
mod connect_bot_transport;
mod connect_http_transport;
mod http_session;
mod http_session_drop;
mod http_session_id_header;
mod mcp_exchange;
mod other_version_refusal;
mod reach_bot_server;
mod recorded_http_url;
mod socket_exchange;

pub use bot_client_hello::bot_client_hello;
pub use botlink_command::botlink_command;
pub use connect_bot_transport::connect_bot_transport;
pub use connect_http_transport::connect_http_transport;
pub use other_version_refusal::other_version_refusal;
pub use reach_bot_server::reach_bot_server;
pub use recorded_http_url::recorded_http_url;
pub use socket_exchange::socket_exchange;
