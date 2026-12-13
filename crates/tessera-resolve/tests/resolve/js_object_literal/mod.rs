//! Object-literal name matching through the real index and resolver.

use crate::promoted_rits::fixture;

use ::shared_model::{EdgeKind, ReferenceKind};
use fixture::Indexed;

struct Case {
    files: &'static [(&'static str, &'static str)],
    source_file: &'static str,
    source: Option<&'static str>,
    line: u32,
    target_file: &'static str,
    target: &'static str,
    present: bool,
    resolution: Option<(f64, &'static str)>,
}

fn check(label: &str, case: Case) {
    let index = Indexed::new(label, case.files);
    let nodes = index.store.nodes_by_file(case.source_file).unwrap();
    let candidates = index.store.nodes_by_file(case.target_file).unwrap();
    let calls: Vec<_> = index
        .edges(case.source_file, EdgeKind::Calls)
        .into_iter()
        .filter(|(edge, target)| {
            edge.line == Some(case.line)
                && target.file_path == case.target_file
                && target.qualified_name == case.target
                && case.source.is_none_or(|source| {
                    nodes.iter().any(|node| node.id == edge.source && node.qualified_name == source)
                })
        })
        .collect();
    let references: Vec<_> = nodes.iter().flat_map(|node| {
        index.store.references_from(&node.id, &[ReferenceKind::Edge(EdgeKind::Calls)])
            .unwrap().into_iter().map(move |reference| (&node.qualified_name, node.kind, reference))
    }).collect();
    assert!(
        candidates.iter().any(|node| node.qualified_name == case.target),
        "target {} not extracted: {candidates:?}", case.target
    );
    assert_eq!(
        !calls.is_empty(), case.present,
        "{}:{} -> {} in {}; calls={calls:?}; source nodes={nodes:?}; remaining calls={references:?}",
        case.source_file, case.line, case.target, case.target_file
    );
    if let Some((confidence, resolved_by)) = case.resolution {
        let metadata = calls[0].0.metadata.as_ref().unwrap();
        assert_eq!(metadata.get("confidence").and_then(|v| v.as_f64()), Some(confidence));
        assert_eq!(metadata.get("resolvedBy").and_then(|v| v.as_str()), Some(resolved_by));
    }
}

macro_rules! cases {
    ($( $test:ident: $case:expr ),* $(,)?) => {
        pub(crate) const ROWS: &[crate::Case] = &[
            $((stringify!($test), || {
                check(stringify!($test), $case);
            }),)*
        ];
    };
}

cases! {
    // Fork isLexicallyReachable :1763-1766 and isObjectMemberReachableByName :15860.
    zit_cross_file_object_member_is_not_a_bare_name: Case {
        files: &[
            ("examples/route-map/index.js", "var users = {\n  list: function(req, res){ res.send('x'); },\n  get: function(req, res){ res.send('y'); }\n};\n"),
            ("lib/request.js", "var req = Object.create(null);\nreq.header = function header(name) {\n  var range = this.get('Range');\n  return range;\n};\n"),
        ],
        source_file: "lib/request.js", source: None, line: 3,
        target_file: "examples/route-map/index.js", target: "users::get", present: false, resolution: None,
    },
    // Fork matchMethodCall :25084, resolveObjectPathMember :16099 and resolveObjectLiteralMember :15431.
    zit_same_file_holder_at_callback_call: Case {
        files: &[("test/Router.js", "function Router() {}\ndescribe('.handle', function () {\n  it('should dispatch', function (done) {\n    var router = new Router();\n    router.route('/foo').get(function (req, res) {\n      res.send('foo');\n    });\n    var res = {\n      send: function (val) {\n        done();\n      }\n    };\n  });\n});\n")],
        source_file: "test/Router.js", source: None, line: 6,
        target_file: "test/Router.js", target: "res::send", present: true,
        resolution: Some((0.85, "instance-method")),
    },
    // Fork resolveObjectLiteralBinding :15571.
    zit_object_binding_follows_function_value: Case {
        files: &[("three.js", "function Vs(a){ return a; }\nfunction Hs(a,b){ return b; }\nconst Ws={clone:Vs,merge:Hs};\nfunction Tl(x){ return Ws.clone(x); }\n")],
        source_file: "three.js", source: Some("Tl"), line: 4,
        target_file: "three.js", target: "Vs", present: true, resolution: None,
    },
    // Fork resolveObjectLiteralBinding :15571, the one-line three.min.js shape.
    zit_minified_object_binding_follows_function_value: Case {
        files: &[("three.min.js", "function Vs(a){return a}function Hs(a,b){return b}const Ws={clone:Vs,merge:Hs};function Tl(x){return Ws.clone(x)}")],
        source_file: "three.min.js", source: Some("Tl"), line: 1,
        target_file: "three.min.js", target: "Vs", present: true, resolution: None,
    },
    // Fork isObjectMemberReachableByName :15867-15871.
    zit_this_reaches_sibling_object_method: Case {
        files: &[("app.js", "const App = {\n  load() { return 1; },\n  init() { return this.load(); }\n};\n")],
        source_file: "app.js", source: Some("App::init"), line: 3,
        target_file: "app.js", target: "App::load", present: true, resolution: None,
    },
    // Fork destructuresMember :15897.
    zit_destructured_binding_reaches_object_method: Case {
        files: &[("app.js", "const App = {\n  load() { return 1; },\n  init() { return this.load(); }\n};\nfunction run() { const { load } = App; load(); }\n")],
        source_file: "app.js", source: Some("run"), line: 5,
        target_file: "app.js", target: "App::load", present: true, resolution: None,
    },
    // Fork isLexicallyReachable :1763-1766 applies the object-member gate only to members.
    zit_cross_file_plain_function_remains_reachable: Case {
        files: &[("lib/use.js", "function run() { get(); }\n"), ("lib/get.js", "function get() {}\n")],
        source_file: "lib/use.js", source: Some("run"), line: 1,
        target_file: "lib/get.js", target: "get", present: true, resolution: None,
    },
}

pub(crate) mod sfc_and_arkts_holders;
