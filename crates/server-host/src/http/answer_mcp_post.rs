use super::{HttpRequest, HttpResponse, HttpShared};

pub fn answer_mcp_post(request: &HttpRequest, shared: &HttpShared) -> HttpResponse {
    ccsrv_mcp::answer_mcp_post(request, shared.transport().as_ref())
}
