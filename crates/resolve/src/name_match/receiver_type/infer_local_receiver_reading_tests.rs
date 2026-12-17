// codechi:test rit
//! The declaration reading keeps the capture as written beside the normalized type and its line (fork
//! name-matcher.ts:23614-23621), for Go as for the other pattern languages.

use super::go_receiver_fixture::{go_receiver_project, go_ref, RUN_LINE};
use super::infer_local_receiver_reading::infer_local_receiver_reading;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn zut_infer_local_receiver_reading() {
    let go = go_receiver_project();
    let mut ts = MemoryContext::default();
    ts.add_file("use.ts", "let x: Old;\nconst x = new foo.Bar();\nx.go();");
    let ts_ref = uref("f", "x.go", EdgeKind::Calls.into(), "use.ts", Language::Typescript, 3);
    let go_ref = go_ref("lg.Save", EdgeKind::Calls.into(), RUN_LINE);
    let mut rb = MemoryContext::default();
    let spec = "def run\n  test_server = SSLTestServer.new(rsa_key: key)\n  test_server.start\nend\n";
    rb.add_file("spec.rb", spec);
    let rb_ref = uref("f", "test_server.start", EdgeKind::Calls.into(), "spec.rb", Language::Ruby, 3);
    let mut rb_ns = MemoryContext::default();
    rb_ns.add_file("a.rb", "http = Net::HTTP.new(host)\nhttp.start\n");
    let rb_ns_ref = uref("f", "http.start", EdgeKind::Calls.into(), "a.rb", Language::Ruby, 2);
    let rows = [
        ("a dotted JS constructor", infer_local_receiver_reading("x", &ts_ref, &ts), Some(("Bar", 2, "foo.Bar"))),
        ("a Go package-level var", infer_local_receiver_reading("lg", &go_ref, &go), Some(("Store", 11, "store.Store"))),
        ("a Go name nothing declares", infer_local_receiver_reading("nobody", &go_ref, &go), None),
        (
            "a Ruby constructed local",
            infer_local_receiver_reading("test_server", &rb_ref, &rb),
            Some(("SSLTestServer", 2, "SSLTestServer")),
        ),
        ("a Ruby namespaced class", infer_local_receiver_reading("http", &rb_ns_ref, &rb_ns), Some(("HTTP", 1, "Net::HTTP"))),
    ];
    for (label, got, want) in rows {
        let got = got.as_ref().map(|(name, line, raw)| (name.as_str(), *line, raw.as_str()));
        assert_eq!(got, want, "{label}");
    }
}
