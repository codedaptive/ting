use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    // fork const-alias-flow.test.ts:188 'links a member of an imported namespace, however deep'. The flow from `run`
    // (tools crates) is replaced by the edge it starts on: run calls the const `chosen`.
    ("zit_links_a_member_of_an_imported_namespace_however_deep", || {
        let p = synthesized(&[
            ("path.ts", PATHS),
            ("fns.ts", "export function join() {}\n"),
            (
                "use.ts",
                "import * as fns from './fns';
import * as paths from './path';
export const direct = fns.join;
export const deep = paths.win32.extname;
export const chosen = paths.extname;
export function run() { chosen('x'); }
",
            ),
        ]);
        assert_rows(
            &p,
            &[
                ("use.ts", "direct", &["fns.ts:join"]),
                ("use.ts", "deep", &["path.ts:win32::extname"]),
                // fork const-alias-flow.test.ts:204
                ("use.ts", "chosen", &["path.ts:extname"]),
            ],
        );
        let run = p.nodes_named("run", "use.ts").remove(0);
        assert_eq!(calls_of(&p, &run), strings(&["use.ts:chosen"]), "run -> chosen");
    }),
    // fork const-alias-flow.test.ts:208 'links a member through a named import, a default import and a barrel'
    ("zit_links_a_member_through_a_named_import_a_default_import_and_a_barrel", || {
        let p = synthesized(&[
            ("path.ts", PATHS),
            ("barrel.ts", "export * from './path';\n"),
            ("d.ts", "const api = { run() {} };\nexport default api;\n"),
            (
                "use.ts",
                "import { win32 as w } from './barrel';
import api from './d';
export const named = w.extname;
export const fromDefault = api.run;
",
            ),
        ]);
        assert_rows(
            &p,
            &[
                ("use.ts", "named", &["path.ts:win32::extname"]),
                ("use.ts", "fromDefault", &["d.ts:api::run"]),
            ],
        );
    }),
    // fork const-alias-flow.test.ts:226 'links what a default import or a CommonJS require states'
    ("zit_links_what_a_default_import_or_a_commonjs_require_states", || {
        let p = synthesized(&[
            ("stated.ts", "export function other() {}\nexport default function parse() {}\n"),
            ("barrel.ts", "export { default } from './stated';\n"),
            ("impl.js", "function impl() {}\nmodule.exports = impl;\n"),
            ("klass.js", "class K { static make() {} }\nmodule.exports = K;\n"),
            (
                "use.ts",
                "import parse from './stated';
import forwarded from './barrel';
export const direct = parse;
export const through = forwarded;
",
            ),
            (
                "use.js",
                "const impl = require('./impl');
const K = require('./klass');
const alias = impl;
const make = K.make;
module.exports = { alias, make };
",
            ),
        ]);
        assert_rows(
            &p,
            &[
                ("use.ts", "direct", &["stated.ts:parse"]),
                ("use.ts", "through", &["stated.ts:parse"]),
                ("use.js", "alias", &["impl.js:impl"]),
                ("use.js", "make", &["klass.js:K::make"]),
            ],
        );
    }),
    // fork const-alias-flow.test.ts:257 'links a function an object only names, in its file or through an import'
    ("zit_links_a_function_an_object_only_names_in_its_file_or_through_an_import", || {
        let p = synthesized(&[
            ("impl.ts", "export function load() {}\n"),
            (
                "api.ts",
                "import { load } from './impl';
function save() {}
export const api = { load, write: save };
export const fromImport = api.load;
export const fromFile = api.write;
",
            ),
        ]);
        assert_rows(
            &p,
            &[("api.ts", "fromImport", &["impl.ts:load"]), ("api.ts", "fromFile", &["api.ts:save"])],
        );
    }),
];
