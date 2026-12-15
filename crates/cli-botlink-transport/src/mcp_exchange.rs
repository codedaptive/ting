//! One request of the `--http` transport to the machine server.

use cli_botlink_args::LocalHttpUrl;
use ::server_host_transport::http::http_exchange;
use ::server_host_transport::http::HttpRequest;
use ::server_host_transport::http::HttpResponse;

/// One request to `url` with `headers`, then `Content-Type: application/json` and the `Accept` streamable HTTP
/// asks for, and no timeout: a long tool call is legitimate.
pub(super) fn mcp_exchange(
    url: &LocalHttpUrl,
    method: &str,
    mut headers: Vec<(String, String)>,
    body: String,
) -> std::io::Result<HttpResponse> {
    headers.push(("Content-Type".to_string(), "application/json".to_string()));
    headers.push(("Accept".to_string(), "application/json, text/event-stream".to_string()));
    http_exchange(
        url.port,
        &HttpRequest {
            method: method.to_string(),
            path: url.path.clone(),
            headers,
            body: body.into_bytes(),
        },
        None,
    )
}
