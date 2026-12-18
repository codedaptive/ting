use super::find_header::find_header;
use super::{peers_from_headers, HttpRequest, HttpResponse, HttpShared};
use crate::daemon::session_for_peers;
use serde_json::Value;
use std::time::Instant;

pub fn answer_mcp_post(request: &HttpRequest, shared: &HttpShared) -> HttpResponse {
    let headers = &request.headers;
    if !find_header(headers, "Content-Type").is_some_and(|value| {
        value.split_once(';').map_or(value, |(media, _)| media).trim().eq_ignore_ascii_case("application/json")
    }) {
        return HttpResponse::empty(415);
    }
    let message = String::from_utf8_lossy(&request.body);
    if serde_json::from_str::<Value>(&message)
        .is_ok_and(|value| value.get("method").and_then(Value::as_str) == Some("initialize"))
    {
        let peers = peers_from_headers(
            find_header(headers, "Ccting-Launch-Dir"),
            find_header(headers, "Ccting-Focus"),
            find_header(headers, "Ccting-Tools"),
            find_header(headers, "Ccting-Session"),
        );
        if let Some(dir) = peers.launch_dir.as_deref() {
            crate::protocol::queue_open_build(&shared.engine, dir);
        }
        let session = session_for_peers(Some(&peers), shared.engine.clone(), shared.process_tools.as_deref());
        let reply = session.handle_line(&message);
        let Ok(id) = shared.sessions.open(session, Instant::now()) else {
            return HttpResponse::empty(500);
        };
        let mut response = reply_response(reply);
        response.headers.push(("Mcp-Session-Id".to_string(), id));
        return response;
    }
    let Some(id) = find_header(headers, "Mcp-Session-Id") else {
        return HttpResponse::empty(400);
    };
    match shared.sessions.find(id, Instant::now()) {
        Some(session) => reply_response(session.handle_line(&message)),
        None => HttpResponse::empty(404),
    }
}

fn reply_response(reply: Option<String>) -> HttpResponse {
    match reply {
        Some(reply) => HttpResponse {
            status: 200,
            headers: vec![("Content-Type".to_string(), "application/json".to_string())],
            body: reply.into_bytes(),
        },
        None => HttpResponse::empty(202),
    }
}
