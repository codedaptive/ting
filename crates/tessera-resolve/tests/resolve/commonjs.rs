//! CommonJS `require` and module paths: a file import links the module file, a package stays outside.

use serde_json::json;

use crate::support::Project;

fn express() -> Project {
    Project::new()
        .json("package.json", json!({"name": "web", "main": "index.js"}))
        .src("index.js", "module.exports = require('./lib/express');\n")
        .src(
            "lib/express.js",
            "var EventEmitter = require('events').EventEmitter;\nvar mixin = require('merge-descriptors');\nvar proto = require('./application');\nvar req = require('./request');\n\nfunction createApplication() {\n  return 1;\n}\n\nmodule.exports = createApplication;\n",
        )
        .src("lib/application.js", "var app = exports = module.exports = {};\napp.init = function init() {};\n")
        .src("lib/request.js", "var req = Object.create({});\nmodule.exports = req;\n")
        .src("test/app.js", "var express = require('..');\nvar assert = require(\"assert\");\n")
        .src(
            "src/main.ts",
            "import './polyfills';\nimport helper = require('./helper');\nexport const value = helper.run();\n",
        )
        .src("src/polyfills.ts", "export {};\n")
        .src("src/helper.ts", "export function run(): number {\n  return 1;\n}\n")
}

pub(crate) const CASES: &[crate::Case] = &[
    ("imports_the_files_a_module_requires_and_no_package", || {
        let p = express();
        assert_eq!(
            p.import("lib/express.js", "./application").as_deref(),
            Some("file lib/application.js")
        );
        assert_eq!(
            p.import("lib/express.js", "./request").as_deref(),
            Some("file lib/request.js")
        );
        assert_eq!(p.import("lib/express.js", "merge-descriptors"), None);
        assert_eq!(p.import("lib/express.js", "events"), None);
    }),
    ("follows_a_directory_require_to_its_entry", || {
        let p = express();
        assert_eq!(
            p.import("index.js", "./lib/express").as_deref(),
            Some("file lib/express.js")
        );
        assert_eq!(
            p.import("test/app.js", "..").as_deref(),
            Some("file index.js")
        );
    }),
    ("a_module_path_reaches_an_extensionless_side_effect_imports_file", || {
        let p = express();
        assert_eq!(
            p.import("src/main.ts", "./polyfills").as_deref(),
            Some("file src/polyfills.ts")
        );
        assert_eq!(
            p.import("src/main.ts", "./helper").as_deref(),
            Some("file src/helper.ts")
        );
    }),
    ("a_required_value_resolves_to_the_commonjs_default_export", || {
        let p = express()
            .src("src/app.js", "const createApplication = require('../lib/express');\nfunction run() { return createApplication(); }\n");
        // `module.exports = createApplication` names a function of the file.
        assert_eq!(
            p.call("src/app.js", "run", "createApplication").as_deref(),
            Some("createApplication@lib/express.js")
        );
    }),
];
