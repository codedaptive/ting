//! `go_grpc_server_arity`: the arity a gRPC server implements an RPC with (fork 4fdda779,
//! callback-synthesizer.ts:1043-1058, `goGrpcServerArity`).

use std::sync::LazyLock;

use regex::Regex;

use crate::go_signature_parts::go_signature_parts;

// A generated client's last parameter: `opts ...grpc.CallOption`, its name optional. The fork's `\w` is ASCII.
// A compile error reads no signature as a client's.
static CALL_OPTIONS: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^(?:[A-Za-z_][A-Za-z0-9_]*\s+)?\.\.\.\s*(?:grpc\.)?CallOption$"));

/// The `params/results` a gRPC server implements an RPC with, read off the generated client's signature for it. A
/// unary call (`Range(ctx, in *RangeRequest, opts ...grpc.CallOption) (*RangeResponse, error)`: two results, the
/// first a pointer) is served without the call options, `2/2`; a streaming one (`Watch(ctx, opts
/// ...grpc.CallOption) (Watch_WatchClient, error)`) gets its stream in their place and returns an error, `1/1`.
/// `None` when the last parameter is no call-options list, so the signature is no client's.
pub(crate) fn go_grpc_server_arity(signature: Option<&str>) -> Option<String> {
    let (params, results) = go_signature_parts(signature)?;
    let opts = params.last()?;
    if !CALL_OPTIONS.as_ref().is_ok_and(|r| r.is_match(opts)) {
        return None;
    }
    let unary = results.len() == 2 && results[0].starts_with('*');
    Some(format!("{}/{}", params.len() - 1, if unary { 2 } else { 1 }))
}
