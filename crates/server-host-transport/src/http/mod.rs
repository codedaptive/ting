//! The machine server's MCP streamable HTTP transport on 127.0.0.1 (spec items 20 and 21). The transport is
//! ccsrvlib's (`ccsrv_mcp`), and Ting gives it the session an `initialize` POST's `Ccting-*`
//! headers scope, as a socket client's hello would scope it (`TingHttp`).

mod peers_from_headers;
mod ting_http;
pub use peers_from_headers::peers_from_headers;
pub use ting_http::TingHttp;
