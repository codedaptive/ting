mod accept_http_connections;
mod answer_http_request;
mod answer_mcp_delete;
mod answer_mcp_post;
mod bind_http_port;
mod http_listener;
mod http_listener_connections;
mod http_listener_shared;
mod http_listener_stop;
mod http_session_entry;
mod http_session_idle;
mod http_sessions;
mod http_sessions_end;
mod http_sessions_find;
mod http_sessions_live_count;
mod http_sessions_open;
mod http_shared;
mod peers_from_headers;
mod probe_http_server;
mod serve_http_connection;
mod start_http_listener;
mod start_http_listener_with_drain;
mod ting_http;

pub use accept_http_connections::accept_http_connections;
pub use answer_http_request::answer_http_request;
pub use answer_mcp_delete::answer_mcp_delete;
pub use answer_mcp_post::answer_mcp_post;
pub use bind_http_port::{bind_http_port, BoundHttpPort};
pub use ccsrv_mcp::{
    find_header, http_exchange, is_local_host, is_local_origin, new_session_id, pick_free_port,
    read_http_port, read_http_request, read_http_response, record_http_port, write_http_response,
    HttpProbe, HttpReadError, HttpRequest, HttpResponse, MAX_HTTP_BODY_BYTES,
};
pub use http_listener::HttpListener;
pub use http_sessions::HttpSessions;
pub use http_shared::HttpShared;
pub use peers_from_headers::peers_from_headers;
pub use probe_http_server::probe_http_server;
pub use serve_http_connection::serve_http_connection;
pub use start_http_listener::start_http_listener;
pub(crate) use start_http_listener_with_drain::start_http_listener_with_drain;

#[cfg(test)]
mod test_shared;

#[cfg(test)]
mod answer_http_request_tests;
#[cfg(test)]
mod answer_mcp_delete_tests;
#[cfg(test)]
mod answer_mcp_post_tests;
#[cfg(test)]
mod find_header_tests;
#[cfg(test)]
mod http_sessions_end_tests;
#[cfg(test)]
mod http_sessions_find_tests;
#[cfg(test)]
mod http_sessions_live_count_tests;
#[cfg(test)]
mod http_sessions_open_tests;
#[cfg(test)]
mod http_shared_tests;
#[cfg(test)]
mod is_local_host_tests;
#[cfg(test)]
mod is_local_origin_tests;
#[cfg(test)]
mod new_session_id_tests;
#[cfg(test)]
mod peers_from_headers_tests;
#[cfg(test)]
mod read_http_port_tests;
#[cfg(test)]
mod read_http_request_tests;
#[cfg(test)]
mod read_http_response_tests;
#[cfg(test)]
mod write_http_response_tests;
