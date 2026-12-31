//! Reaching the one Ting server on this machine for a botLink operation.

use super::{bot_client_hello, other_version_refusal, reach_bot_server, socket_exchange, BotTransport};
use super::{connect_http_transport, BotHttp, BotServer};
use ::cli_support::ServeEnv;
use ::server_host::local_ipc::local_endpoint;
use ::server_host::proxy::connect_with_hello;
use ::server_host::proxy::ServerConnect;
use ::server_host::proxy::SERVER_HELLO_TIMEOUT;
use std::path::Path;

/// A transport on a session of the machine server, or the failure to report (exit 1). The server is the one
/// at `socket` when given (never started), otherwise the one of the state dir `env` names, found or started
/// as every CLI command finds or starts it (`reach_bot_server`): a state dir that cannot be named fails with
/// its own error before any server is looked for, and a server that cannot be reached or started fails with
/// `ReachFailure`'s text.
/// Either way it must run this release; at a given `socket`, a server of another version is refused with
/// `other_version_refusal`, the message `connect_http_transport` refuses one with. The client hello
/// (`bot_client_hello`) makes the session any MCP client's: anchored at `launch_dir`, no focus, and this
/// process's `CCTING_MCP_TOOLS` as its allowlist, applied by the server to the listing and the calls. Over
/// the socket botLink sends no `initialize`: the server's sessions need none, and each operation is one
/// connection.
pub fn connect_bot_transport(
    socket: Option<&Path>,
    env: &ServeEnv,
    launch_dir: &Path,
) -> Result<BotTransport, String> {
    let version = env!("CARGO_PKG_VERSION");
    let hello = bot_client_hello(env, launch_dir);
    let mut stream = match socket {
        Some(socket) => match connect_with_hello(socket, version, SERVER_HELLO_TIMEOUT, &hello) {
            ServerConnect::Connected(stream) => stream,
            ServerConnect::OlderVersion(other) | ServerConnect::OtherVersion(other) => {
                return Err(other_version_refusal(&socket.display().to_string(), &other, version))
            }
            ServerConnect::Unreachable => {
                return Err(format!(
                    "no Ting server answered on {}",
                    socket.display()
                ))
            }
        },
        None => match reach_bot_server(env, &hello)? {
            BotServer::Socket(stream) => stream,
            BotServer::Http(url) => return connect_http_transport(&BotHttp::Url(url), env, launch_dir),
        },
    };
    Ok(BotTransport {
        kind: "socket".to_string(),
        endpoint: local_endpoint(&stream),
        build: Some(version.to_string()),
        send: Box::new(move |frame, last| socket_exchange(&mut stream, frame, last)),
    })
}
