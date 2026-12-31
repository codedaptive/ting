use super::{mcp_exchange, other_version_refusal, recorded_http_url, BotHttp, BotTransport, HttpSession};
use ::cli_support::ServeEnv;
use ::server_core::protocol::PROTOCOL_VERSION;
use ::server_host::http::find_header;
use ::server_host::http::HttpResponse;
use serde_json::{json, Value};
use std::path::Path;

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
            ("Ccting-Session".to_string(), env.session.clone().unwrap_or_default()),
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
