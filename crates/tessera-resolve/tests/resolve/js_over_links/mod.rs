//! Fork 4fdda779 name-matcher boundaries, through extraction, the resolver driver and the store.

use crate::promoted_rits::fixture;

use ::shared_model::{EdgeKind, NodeKind};
use fixture::Indexed;

struct Check {
    source: &'static str,
    line: u32,
    kind: EdgeKind,
    name: &'static str,
    candidate_file: &'static str,
    expected: Option<(&'static str, NodeKind)>,
}

fn check(index: &Indexed, check: &Check) -> Option<String> {
    let candidates = index.store.nodes_by_file(check.candidate_file).unwrap();
    assert!(
        candidates.iter().any(|node| node.name == check.name),
        "fixture must contain the competing {}: {candidates:?}",
        check.name
    );
    let edges: Vec<_> = index
        .edges(check.source, check.kind)
        .into_iter()
        .filter(|(edge, target)| edge.line == Some(check.line) && target.name == check.name)
        .map(|(_, target)| (target.file_path, target.qualified_name, target.kind))
        .collect();
    let expected: Vec<_> = check
        .expected
        .iter()
        .map(|(qualified, kind)| {
            (
                check.candidate_file.to_string(),
                qualified.to_string(),
                *kind,
            )
        })
        .collect();
    (edges != expected).then(|| {
        format!(
            "{:?} {} at {}:{}: got {edges:?}, expected {expected:?}",
            check.kind, check.name, check.source, check.line
        )
    })
}

macro_rules! cases {
    ($( $test:ident: { files: $files:expr, checks: $checks:expr } ),* $(,)?) => {
        pub(crate) const ROWS: &[crate::Case] = &[
            $((stringify!($test), || {
                let index = Indexed::new(stringify!($test), $files);
                let failures: Vec<_> = $checks.iter().filter_map(|assertion| check(&index, assertion)).collect();
                assert!(failures.is_empty(), "{failures:#?}");
            }),)*
        ];
    };
}

cases! {
    zit_external_require: {
        files: &[
            ("package.json", r#"{"devDependencies":{"supertest":"*"}}"#),
            ("test/a.js", "var request = require('supertest');\nfunction t(){ request(app).get('/'); }\n"),
            ("lib/request.js", "function request() {}\n"),
        ],
        checks: [Check { source: "test/a.js", line: 2, kind: EdgeKind::Calls, name: "request", candidate_file: "lib/request.js", expected: None }]
    },
    zit_external_comma_declarator: {
        files: &[
            ("package.json", r#"{"devDependencies":{"supertest":"*"}}"#),
            ("test/a.js", "var express = require('../'), request = require('supertest');\nfunction t(){ request(app).get('/'); }\n"),
            ("lib/request.js", "function request() {}\n"),
        ],
        checks: [Check { source: "test/a.js", line: 2, kind: EdgeKind::Calls, name: "request", candidate_file: "lib/request.js", expected: None }]
    },
    zit_one_line_builtin_shadow: {
        files: &[("wrapper.js", "var t=require(\"path\");function ae(e){function t(x){return x}return t(e)}")],
        checks: [Check { source: "wrapper.js", line: 1, kind: EdgeKind::Calls, name: "t", candidate_file: "wrapper.js", expected: None }]
    },
    zit_shadow_elsewhere_keeps_no_answer: {
        files: &[
            ("package.json", r#"{"dependencies":{"debug":"*"}}"#),
            ("src/a.js", "const debug = require('debug');\nfunction f() {\n  function debug(x) { return x }\n  return debug(1)\n}\nfunction g() {\n  return debug(2)\n}\n"),
        ],
        checks: [
            Check { source: "src/a.js", line: 4, kind: EdgeKind::Calls, name: "debug", candidate_file: "src/a.js", expected: Some(("f::debug", NodeKind::Function)) },
            Check { source: "src/a.js", line: 7, kind: EdgeKind::Calls, name: "debug", candidate_file: "src/a.js", expected: None },
        ]
    },
    zit_builtin_constructor: {
        files: &[
            ("src/use.js", "const { AsyncLocalStorage } = require('node:async_hooks');\nfunction run(){ return new AsyncLocalStorage() }\n"),
            ("src/other.js", "class AsyncLocalStorage {}\n"),
        ],
        checks: [Check { source: "src/use.js", line: 2, kind: EdgeKind::Instantiates, name: "AsyncLocalStorage", candidate_file: "src/other.js", expected: None }]
    },
    zit_external_import_and_call: {
        files: &[
            ("package.json", r#"{"dependencies":{"delay":"*"}}"#),
            ("test/fetch.ts", "import delay from 'delay';\nexport function run(){ return delay(10) }\n"),
            ("test/retry-options.ts", "export const retryOnce = { limit: 1, delay: () => 0 };\n"),
        ],
        checks: [
            Check { source: "test/fetch.ts", line: 2, kind: EdgeKind::Calls, name: "delay", candidate_file: "test/retry-options.ts", expected: None },
            Check { source: "test/fetch.ts", line: 1, kind: EdgeKind::Imports, name: "delay", candidate_file: "test/retry-options.ts", expected: None },
        ]
    },
    zit_relative_require_keeps_project_binding: {
        files: &[
            ("src/a.js", "const { load } = require('./m');\nfunction run(){ load() }\n"),
            ("src/m.js", "function load() {}\nmodule.exports = { load };\n"),
        ],
        checks: [Check { source: "src/a.js", line: 2, kind: EdgeKind::Calls, name: "load", candidate_file: "src/m.js", expected: Some(("load", NodeKind::Function)) }]
    },
    zit_local_const_in_tsx: {
        files: &[
            ("src/create.ts", "export function create() {}\n"),
            ("tests/a.test.tsx", "import { create } from '../src/create';\ntest('x', () => {\n  const useBoundStore = create();\n  useBoundStore();\n});\n"),
            ("tests/b.test.tsx", "export function useBoundStore() {}\n"),
        ],
        checks: [Check { source: "tests/a.test.tsx", line: 4, kind: EdgeKind::Calls, name: "useBoundStore", candidate_file: "tests/b.test.tsx", expected: None }]
    },
    zit_local_const_from_member_call: {
        files: &[
            ("test/utils.js", "function run(utils) {\n  const fn = utils.compileETag(true);\n  fn('x');\n}\n"),
            ("lib/other.js", "function fn() {}\n"),
        ],
        checks: [Check { source: "test/utils.js", line: 3, kind: EdgeKind::Calls, name: "fn", candidate_file: "lib/other.js", expected: None }]
    },
    zit_local_arrow_parameter: {
        files: &[
            ("src/a.js", "function run() {\n  return new Promise((resolve, reject) => {\n    resolve(1)\n  });\n}\n"),
            ("src/b.js", "export function resolve() {}\n"),
        ],
        checks: [Check { source: "src/a.js", line: 3, kind: EdgeKind::Calls, name: "resolve", candidate_file: "src/b.js", expected: None }]
    },
    zit_unexported_esm_class: {
        files: &[
            ("test/headers.ts", "import test from 'ava';\nclass Headers {}\n"),
            ("test/other.ts", "import test from 'ava';\nexport function run(){ return new Headers() }\n"),
        ],
        checks: [Check { source: "test/other.ts", line: 2, kind: EdgeKind::Instantiates, name: "Headers", candidate_file: "test/headers.ts", expected: None }]
    },
    zit_exported_esm_class: {
        files: &[
            ("test/headers.ts", "import test from 'ava';\nexport class Headers {}\n"),
            ("test/other.ts", "import test from 'ava';\nexport function run(){ return new Headers() }\n"),
        ],
        checks: [Check { source: "test/other.ts", line: 2, kind: EdgeKind::Instantiates, name: "Headers", candidate_file: "test/headers.ts", expected: Some(("Headers", NodeKind::Class)) }]
    },
    zit_sealed_module_function: {
        files: &[
            ("src/sealed.js", "import x from 'external';\nfunction helper() {}\n"),
            ("src/use.js", "function run(){ helper() }\n"),
        ],
        checks: [Check { source: "src/use.js", line: 1, kind: EdgeKind::Calls, name: "helper", candidate_file: "src/sealed.js", expected: None }]
    },
    zit_json_require_is_not_callable: {
        files: &[
            ("src/data.json", "{}"),
            ("src/use.js", "const data = require('./data.json');\nfunction run(){ data() }\n"),
        ],
        checks: [Check { source: "src/use.js", line: 2, kind: EdgeKind::Calls, name: "data", candidate_file: "src/use.js", expected: None }]
    },
    // Fork 4fdda779 drops it: the local `var View` shadows the import (index.ts:1652, name-matcher.ts:13919-13938).
    zit_import_shadowed_by_local_var: {
        files: &[
            ("lib/view.js", "function View(name, options) {}\nmodule.exports = View;\n"),
            ("lib/application.js", "var View = require('./view');\nfunction render(name) {\n  var View = this.get('view');\n  var v = new View(name);\n}\n"),
        ],
        checks: [Check { source: "lib/application.js", line: 4, kind: EdgeKind::Instantiates, name: "View", candidate_file: "lib/view.js", expected: None }]
    },
    // Fork 4fdda779: a member read through a default require of a forwarding module is what the module exports under
    // that name, the variable `exports.Router` binds (import-resolver.ts:3433-3438, 3488).
    zit_member_through_forwarded_default_require: {
        files: &[
            ("index.js", "module.exports = require('./lib/express');\n"),
            ("lib/express.js", "var Router = require('router');\nexports = module.exports = createApplication;\nfunction createApplication() { return {}; }\nexports.Router = Router;\n"),
            ("examples/api.js", "var express = require('..');\nvar apiv1 = express.Router();\n"),
        ],
        checks: [Check { source: "examples/api.js", line: 2, kind: EdgeKind::Calls, name: "Router", candidate_file: "lib/express.js", expected: Some(("Router", NodeKind::Variable)) }]
    },
}

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_function_value_from_package_is_not_a_project_function", || {
        let rows = [
            ("external", "import { noop } from 'lodash';\nexport function run(p) { return p.then(noop) }\n", 2, None),
            ("project", "import { noop } from 'stub-utils';\nexport function run(p) { return p.then(noop) }\n", 2, Some(("noop", NodeKind::Function))),
        ];
        let mut failures = Vec::new();
        for (label, source, line, expected) in rows {
            let index = Indexed::new(label, &[
                ("package.json", r#"{"dependencies":{"lodash":"*"}}"#),
                ("src/use.js", source),
                ("src/stub.js", "export function noop() {}\n"),
            ]);
            if let Some(failure) = check(&index, &Check {
                source: "src/use.js", line, kind: EdgeKind::References, name: "noop",
                candidate_file: "src/stub.js", expected,
            }) {
                failures.push(format!("{label}: {failure}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }),
];
