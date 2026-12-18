// codechi:test zit
//! Fork 4fdda779 callback-synthesizer.ts:1310-1332 (`wantedArities`).

use super::go_implements_fixture_tests::Go;
use super::go_types_method_arities_tests::arities;
use ::shared::NodeKind;

const RANGE: (&str, &str) = ("Range", "(ctx context.Context, in *RangeRequest, opts ...grpc.CallOption) (*RangeResponse, error)");
const WATCH: (&str, &str) = ("Watch", "(ctx context.Context, opts ...grpc.CallOption) (Watch_WatchClient, error)");

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_go_types_wanted_arities() {
        let go = Go::default()
            .ty("KVClient", NodeKind::Interface, "pkg/kv.go", 1, &[RANGE, WATCH])
            .ty("Plain", NodeKind::Interface, "pkg/plain.go", 1, &[RANGE, ("Get", "(id string) string")])
            .ty("LogWriter", NodeKind::Interface, "pkg/log.go", 1, &[RANGE])
            .outside("LogWriter", "error", "pkg/log.go", 5);
        go.with_types(|types| {
            let rows = [
                ("KVClient", arities(&[("Range", Some(&["3/2", "2/2"])), ("Watch", Some(&["2/2", "1/1"]))])),
                ("Plain", arities(&[("Range", Some(&["3/2"])), ("Get", Some(&["1/1"]))])),
                ("LogWriter", arities(&[("Range", Some(&["3/2", "2/2"])), ("Error", Some(&["0/1"]))])),
            ];
            for (id, want) in rows {
                assert_eq!(types.wanted_arities(id), want, "{id}");
            }
        });
    }
}
