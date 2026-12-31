// codechi:test zut
//! Fork 4fdda779 callback-synthesizer.ts:1043-1058 (`goGrpcServerArity`); the unary and streaming rows are its doc
//! comment's.

use super::go_grpc_server_arity;

#[test]
fn zut_go_grpc_server_arity() {
    let rows: &[(Option<&str>, Option<&str>)] = &[
        (Some("(ctx context.Context, in *RangeRequest, opts ...grpc.CallOption) (*RangeResponse, error)"), Some("2/2")),
        (Some("(ctx context.Context, opts ...grpc.CallOption) (Watch_WatchClient, error)"), Some("1/1")),
        (Some("(ctx context.Context, opts ...CallOption) (*R, error)"), Some("1/2")),
        (Some("(ctx, ...grpc.CallOption) (*R, error)"), Some("1/2")),
        (Some("(ctx context.Context, opts ...grpc.CallOption) error"), Some("1/1")),
        (Some("(ctx context.Context, in *R) (*R, error)"), None),
        (Some("(opts ...other.CallOption) error"), None),
        (Some("()"), None),
        (None, None),
    ];
    for (signature, want) in rows {
        assert_eq!(go_grpc_server_arity(*signature).as_deref(), *want, "{signature:?}");
    }
}
