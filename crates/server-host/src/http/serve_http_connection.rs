use super::HttpShared;
use std::io;
use std::net::TcpStream;

pub fn serve_http_connection(stream: TcpStream, shared: &HttpShared) -> io::Result<()> {
    ccsrv_mcp::serve_http_connection(stream, shared.transport().as_ref())
}
