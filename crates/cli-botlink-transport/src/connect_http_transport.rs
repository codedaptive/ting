//! Reaching the machine server over MCP streamable HTTP for a botLink operation.

use super::mcp_exchange::mcp_exchange;
use super::other_version_refusal::other_version_refusal;
use super::recorded_http_url::recorded_http_url;
use cli_botlink_args::BotHttp;
use cli_botlink_operations::BotTransport;
use super::http_session::HttpSession;
use ::cli_support_server::ServeEnv;
use ::server_core_wire::protocol::PROTOCOL_VERSION;
use ::server_host_transport::http::find_header;
use ::server_host_transport::http::HttpResponse;
use serde_json::{json, Value};
use std::path::Path;

/// A transport on an HTTP session of the machine server, or the failure to report (exit 1). The server is the
/// one at `target`: the URL given (never started), or `/mcp` on the port recorded by the server of the state
/// dir `env` names, found or started first as the socket road does (`recorded_http_url`). The session is
/// opened with an `initialize` POST whose `Ccting-Launch-Dir` (`launch_dir`) and `Ccting-Tools` (this
/// process's `CCTING_MCP_TOOLS`, empty when unset) carry what `connect_bot_transport`'s hello carries, so
/// the session has the same anchor, no focus and the same allowlist. The reply's `serverInfo.version` must be
/// exactly this release, as the socket hello's must: another version is refused with `other_version_refusal`,
/// and a reply naming none is no Ting server's. Each frame is then POSTed with the `Mcp-Session-Id` the
/// server issued: 200 is the JSON reply, 202 (a notification) `Ok(None)`, any other status an error naming it.
/// A frame whose `method` is `initialize` is not sent but refused with an error: the server would open a second
/// session for it that nothing ends, and this transport already holds its own. Every POST
/// carries `Content-Type: application/json` (`mcp_exchange`). `send` holds the `HttpSession`, whose drop ends
/// the session with one DELETE: `send` drops it after the `last` frame, and otherwise it drops with the
/// transport, or with this function when a connect fails (a refused version included) after the server issued
/// the id. A frame sent after the `last` one still carries the id, so the server answers it for the ended
/// session. No read timeout: a long tool call is legitimate. `build` is this release, as the socket road's.
pub fn connect_http_transport(
    target: &BotHttp,
    env: &ServeEnv,
    launch_dir: &Path,
) -> Result<BotTransport, String> {
    let url = match target {
        BotHttp::Url(url) => url.clone(),
        BotHttp::Recorded => recorded_http_url(env, launch_dir)?,
    };
    let endpoint = format!("http://{}:{}{}", url.host, url.port, url.path);
    let response = mcp_exchange(
        &url,
        "POST",
        vec![
            ("Ccting-Launch-Dir".to_string(), launch_dir.to_string_lossy().into_owned()),
            ("Ccting-Tools".to_string(), env.tools.clone().unwrap_or_default()),
        ],
        json!({
            "jsonrpc": "2.0",
            "id": 0,
            "method": "initialize",
            "params": {
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {},
                "clientInfo": {"name": "botlink", "version": env!("CARGO_PKG_VERSION")},
            },
        })
        .to_string(),
    )
    .map_err(|e| format!("no Ting server answered on {endpoint} ({e})"))?;
    // The guard exists as soon as the server has issued an id, so a reply that then fails still ends it.
    let session = find_header(&response.headers, "Mcp-Session-Id").map(|id| HttpSession {
        id: id.to_string(),
        url,
    });
    let reply = json_reply(&response, &endpoint)?;
    let Some(session) = session else {
        return Err(format!("the Ting server on {endpoint} issued no Mcp-Session-Id"));
    };
    let version = env!("CARGO_PKG_VERSION");
    match reply.pointer("/result/serverInfo/version").and_then(Value::as_str) {
        Some(theirs) if theirs == version => {}
        Some(theirs) => return Err(other_version_refusal(&endpoint, theirs, version)),
        None => return Err(format!("no Ting server answered on {endpoint}")),
    }
    let url = session.url.clone();
    let id_header = session.id_header();
    let mut session = Some(session);
    Ok(BotTransport {
        kind: "http".to_string(),
        endpoint: Some(endpoint.clone()),
        build: Some(version.to_string()),
        send: Box::new(move |frame: &str, last: bool| {
            let sent = if serde_json::from_str::<Value>(frame).is_ok_and(|f| f["method"] == "initialize") {
                Err("botlink --http opens its own session, so an initialize frame is refused".to_string())
            } else {
                mcp_exchange(&url, "POST", id_header.clone(), frame.to_string())
                    .map_err(|e| format!("cannot reach the Ting server on {endpoint}: {e}"))
                    .and_then(|response| match response.status {
                        202 => Ok(None),
                        _ => json_reply(&response, &endpoint).map(Some),
                    })
            };
            if last {
                drop(session.take());
            }
            sent
        }),
    })
}

/// The JSON body of a 200 `response`; any other status, or a body that is not JSON, is the error.
fn json_reply(response: &HttpResponse, endpoint: &str) -> Result<Value, String> {
    if response.status != 200 {
        return Err(format!(
            "the Ting server on {endpoint} answered HTTP status {}",
            response.status
        ));
    }
    serde_json::from_slice(&response.body)
        .map_err(|_| format!("the Ting server's reply on {endpoint} is not JSON"))
}
