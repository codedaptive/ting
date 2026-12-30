use super::{HttpRequest, HttpResponse, HttpShared};

pub fn answer_http_request(request: &HttpRequest, shared: &HttpShared) -> HttpResponse {
    ccsrv_mcp::answer_http_request(request, shared.transport().as_ref())
}
