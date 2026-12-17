// codechi:test rit
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

use super::is_out_of_repo_binding::is_out_of_repo_binding;

#[test]
fn zut_a_name_bound_from_a_declared_package_or_built_in_is_out_of_repo() {
    // 4fdda779 name-matcher.ts:25652-25657 and index.ts:888-893: the mapping whose local name is the name, its
    // source a declared package or a Node built-in.
    let rows: [(&str, &str, bool); 9] = [
        ("var request = require('supertest');\n", "request", true),
        ("var express = require('../'), request = require('supertest');\n", "request", true),
        ("var express = require('../'), request = require('supertest');\n", "express", false),
        ("const p = require('path');\n", "p", true),
        ("import path from 'node:path';\n", "path", true),
        ("import delay from 'delay';\n", "delay", true),
        ("const { load } = require('./m');\n", "load", false),
        // An undeclared package is the project's namesake.
        ("const pad = require('left-pad');\n", "pad", false),
        ("var request = require('supertest');\n", "other", false),
    ];
    for (source, name, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("package.json", r#"{"dependencies":{"delay":"*"},"devDependencies":{"supertest":"*"}}"#);
        ctx.add_file("src/m.js", "function load() {}\nmodule.exports = { load };\n");
        ctx.add_file("src/a.js", source);
        let r = uref("caller", name, EdgeKind::Calls.into(), "src/a.js", Language::Javascript, 2);
        assert_eq!(is_out_of_repo_binding(name, &r, &ctx, &JsImportResolver::new()), expected, "{name} in {source}");
    }
}
