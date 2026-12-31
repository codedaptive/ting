use super::HttpProbe;
use crate::daemon::TING;

pub fn probe_http_server(port: u16) -> HttpProbe {
    ccsrv_mcp::probe_http_server(&TING, port)
}
