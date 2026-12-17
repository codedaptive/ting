// codechi:test rit
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

use super::is_js_out_of_repo_ref::is_js_out_of_repo_ref;
use crate::name_match::ExactNameMemo;

/// A function node of `src/main.js` spanning `lines`.
type Scope = (&'static str, (u32, u32));

/// One reference in `src/main.js`: its source, name, kind, line, the text its column starts at on that line, the
/// file's function nodes, and the ids exact-name matching is narrowed to (`None`: not narrowed).
type Row =
    (&'static str, &'static str, ReferenceKind, u32, &'static str, &'static [Scope], Option<&'static [&'static str]>);

#[test]
fn zut_a_name_bound_from_an_out_of_repo_package_is_narrowed_by_kind_and_shape() {
    // 4fdda779 name-matcher.ts:14506-14538: any non-`calls` reference to a plain name the file binds from a package
    // outside the repository names nothing; a receiver-less call names only an inner-scope shadow (:14536-14538).
    let calls: ReferenceKind = EdgeKind::Calls.into();
    let instantiates: ReferenceKind = EdgeKind::Instantiates.into();
    let references: ReferenceKind = EdgeKind::References.into();
    let rows: [Row; 13] = [
        ("var request = require('supertest');\nrequest(app);\n", "request", calls, 2, "request(", &[], Some(&[])),
        ("var express = require('../'), request = require('supertest');\nrequest(app);\n", "request", calls, 2, "request(", &[], Some(&[])),
        ("const path = require('node:path');\npath('x');\n", "path", calls, 2, "path(", &[], Some(&[])),
        // One line: the inner `t` does not lie on fewer lines than `ae`, so it shadows nothing.
        ("var t=require('path');function ae(e){function t(x){return x}return t(e)}", "t", calls, 1, "t(e)", &[("ae", (1, 1)), ("t", (1, 1))], Some(&[])),
        ("const {AsyncLocalStorage} = require('node:async_hooks');\nnew AsyncLocalStorage();\n", "AsyncLocalStorage", instantiates, 2, "AsyncLocalStorage", &[], Some(&[])),
        ("import delay from 'delay';\n", "delay", EdgeKind::Imports.into(), 1, "delay", &[], Some(&[])),
        ("var request = require('supertest');\nuse(request);\n", "request", references, 2, "request)", &[], Some(&[])),
        ("var request = require('supertest');\nuse(request);\n", "request", ReferenceKind::FunctionRef, 2, "request)", &[], Some(&[])),
        ("const { load } = require('./m');\nload();\n", "load", calls, 2, "load(", &[], None),
        // An undeclared package is the project's namesake.
        ("const pad = require('left-pad');\npad();\n", "pad", calls, 2, "pad(", &[], None),
        ("var request = require('supertest');\nx.request();\n", "request", calls, 2, "request(", &[], None),
        ("const debug = require('debug');\nfunction f(){\n function debug(){}\n debug()\n}\n", "debug", calls, 4, "debug(", &[("f", (2, 5)), ("debug", (3, 3))], Some(&["debug"])),
        ("const debug = require('debug');\nfunction f(){\n function debug(){}\n}\nfunction g(){ debug() }\n", "debug", calls, 5, "debug(", &[("f", (2, 4)), ("debug", (3, 3)), ("g", (5, 5))], Some(&["debug"])),
    ];
    for (source, name, kind, line, at, scopes, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("package.json", r#"{"dependencies":{"debug":"*","delay":"*"},"devDependencies":{"supertest":"*"}}"#);
        ctx.add_file("src/m.js", "function load() {}\nmodule.exports = { load };\n");
        ctx.add_file("src/main.js", source);
        for (scope, (start, end)) in scopes {
            let mut n = node(scope, NodeKind::Function, scope, scope, "src/main.js", Language::Javascript, *start);
            n.end_line = *end;
            ctx.add_node(n);
        }
        let mut r = uref("caller", name, kind, "src/main.js", Language::Javascript, line);
        let text = source.lines().nth(line as usize - 1).unwrap();
        r.column = u32::try_from(text.rfind(at).unwrap()).unwrap();
        let narrowed = is_js_out_of_repo_ref(&r, &ctx, &JsImportResolver::new(), &ExactNameMemo::default());
        assert_eq!(narrowed, expected.map(|ids| ids.iter().map(|id| id.to_string()).collect()), "{name} in {source}");
    }
}
