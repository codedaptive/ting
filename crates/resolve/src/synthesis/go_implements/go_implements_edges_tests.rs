// codechi:test zut
//! Fork 4fdda779 callback-synthesizer.ts:1060-1131 (the documented cases) and :1132-1482 (`goImplementsEdges`).

use super::go_implements_fixture_tests::Go;
use ::shared::{EdgeKind, NodeKind, Provenance};

fn getter(signature: &str) -> Go {
    Go::default().ty("Getter", NodeKind::Interface, "pkg/getter.go", 1, &[("Get", signature)])
}

const REFRESH: (&str, &str) = ("refresh", "(ctx context.Context) ([]*Group, error)");
const LOG_GO: &str = "package pkg\nimport \"io\"\ntype LogWriter interface {\n\tio.Writer\n}\n";

fn log_writer(write: &str) -> Go {
    Go::default()
        .ty("LogWriter", NodeKind::Interface, "pkg/log.go", 3, &[])
        .outside("LogWriter", "Writer", "pkg/log.go", 4)
        .file("pkg/log.go", LOG_GO)
        .ty("Buf", NodeKind::Struct, "pkg/buf.go", 7, &[("Write", write)])
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_go_implements_edges() {
        let rows: Vec<(&str, Go, &[(&str, &str)])> = vec![
            ("struct covering the interface", getter("(id string) string").ty("Cache", NodeKind::Struct, "pkg/cache.go", 3, &[("Get", "(id string) string")]), &[("Cache", "Getter")]),
            ("arity mismatch", getter("(id types.ID) Peer").ty("Cache", NodeKind::Struct, "pkg/cache.go", 3, &[("Get", "(ctx context.Context, key string) (*Resp, error)")]), &[]),
            ("type mismatch", Go::default().ty("RequestMatcher", NodeKind::Interface, "http/m.go", 1, &[("Match", "(r *http.Request) bool")]).ty("MatchServerName", NodeKind::Struct, "tls/m.go", 1, &[("Match", "(hello *tls.ClientHelloInfo) bool")]), &[]),
            ("unexported method of another package", Go::default().ty("refresher", NodeKind::Interface, "discovery/hetzner/h.go", 1, &[REFRESH]).ty("EC2Discovery", NodeKind::Struct, "discovery/aws/ec2.go", 1, &[REFRESH]), &[]),
            ("unexported method of the same package", Go::default().ty("refresher", NodeKind::Interface, "discovery/hetzner/h.go", 1, &[REFRESH]).ty("Discovery", NodeKind::Struct, "discovery/hetzner/d.go", 1, &[REFRESH]), &[("Discovery", "refresher")]),
            ("empty interface", Go::default().ty("Any", NodeKind::Interface, "pkg/any.go", 1, &[]).ty("Cache", NodeKind::Struct, "pkg/cache.go", 3, &[("Get", "(id string) string")]), &[]),
            ("struct embedding the interface", getter("(id string) string").ty("Wrap", NodeKind::Struct, "pkg/wrap.go", 1, &[]).embed("Wrap", "Getter"), &[]),
            ("covering through an embedded struct, linked after the direct ones", getter("(id string) string").ty("Outer", NodeKind::Struct, "pkg/a.go", 1, &[]).ty("Base", NodeKind::Struct, "pkg/b.go", 1, &[("Get", "(id string) string")]).embed("Outer", "Base"), &[("Base", "Getter"), ("Outer", "Getter")]),
            ("stdlib embedding covered", log_writer("(p []byte) (n int, err error)"), &[("Buf", "LogWriter")]),
            ("stdlib embedding at another arity", log_writer("(p []byte) error"), &[]),
        ];
        for (case, go, want) in rows {
            let edges = go.edges();
            let got: Vec<_> = edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
            assert_eq!(got, want, "{case}");
        }
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_go_implements_edge_fields() {
        let edges = getter("(id string) string").ty("Cache", NodeKind::Struct, "pkg/cache.go", 3, &[("Get", "(id string) string")]).edges();
        let edge = &edges[0];
        assert_eq!((edge.kind, edge.line, edge.column, edge.provenance), (EdgeKind::Implements, Some(3), None, Some(Provenance::Heuristic)));
        assert_eq!(
            serde_json::to_string(edge.metadata.as_ref().unwrap()).unwrap(),
            r#"{"synthesizedBy":"go-implements","via":"Getter","registeredAt":"pkg/cache.go:3"}"#
        );
    }
}
