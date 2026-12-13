use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    // fork const-alias-flow.test.ts:335 'a member that is data'
    ("zit_a_member_that_is_data", || {
        let p = synthesized(&[
            ("path.ts", PATHS),
            (
                "m.ts",
                "import { win32, posix } from './path';
export class C { static size = 3; width = 1; }
export enum Color { Red, Blue }
export const data = { count: 1, label: 'x', nested: { value: 2 } };
const isWin = false;
export const sep = isWin ? win32.sep : posix.sep;
export const size = C.size;
export const width = C.width;
export const red = Color.Red;
export const count = data.count ?? 0;
export const nested = data.nested.value;
export const missing = data.nothing;
export const flag = isWin;
",
            ),
        ]);
        for name in ["sep", "size", "width", "red", "count", "nested", "missing", "flag"] {
            assert_eq!(alias_targets(&p, "m.ts", name), Vec::<String>::new(), "{name}");
        }
    }),
    // fork const-alias-flow.test.ts:358 'a const holding a class'
    ("zit_a_const_holding_a_class", || {
        let p = synthesized(&[(
            "m.ts",
            "export class A { run() {} }
export class B { run() {} }
const isA = false;
export const Chosen = isA ? A : B;
",
        )]);
        assert_eq!(alias_targets(&p, "m.ts", "Chosen"), Vec::<String>::new());
    }),
    // fork const-alias-flow.test.ts:369 'a const handing on another const that names no function'
    ("zit_a_const_handing_on_another_const_that_names_no_function", || {
        let p = synthesized(&[(
            "m.ts",
            "export const size = 3;
export const data = { count: 1 };
export const first = data.count;
export const second = first;
export const third = size;
",
        )]);
        for name in ["first", "second", "third"] {
            assert_eq!(alias_targets(&p, "m.ts", name), Vec::<String>::new(), "{name}");
        }
    }),
    // fork const-alias-flow.test.ts:381 'two consts that only name each other'
    ("zit_two_consts_that_only_name_each_other", || {
        let p = synthesized(&[("m.ts", "export const a = b;\nexport const b = a;\n")]);
        for name in ["a", "b"] {
            assert_eq!(alias_targets(&p, "m.ts", name), Vec::<String>::new(), "{name}");
        }
    }),
    // fork const-alias-flow.test.ts:391 'a receiver the file does not bind, whatever the project declares by that member
    // name'
    ("zit_a_receiver_the_file_does_not_bind_whatever_the_project_declares_by_that_member_name", || {
        let p = synthesized(&[
            (
                "other.ts",
                "export function keys() {}
export class Service { handler() {} }
export const config = { handler() {} };
",
            ),
            (
                "m.ts",
                "export const fromGlobal = Object.keys;
export const fromUnknown = settings.handler;
declare const settings: { handler(): void };
export const fromWindow = window.config.handler;
",
            ),
        ]);
        for name in ["fromGlobal", "fromUnknown", "fromWindow"] {
            assert_eq!(alias_targets(&p, "m.ts", name), Vec::<String>::new(), "{name}");
        }
    }),
    // fork const-alias-flow.test.ts:406 "a default import the module doesn't state, where the resolver guesses at its
    // first export"
    ("zit_a_default_import_the_module_doesn_t_state_where_the_resolver_guesses_at_its_first_export", || {
        let p = synthesized(&[
            (
                "first-class.ts",
                "export class K { static make() {} }
declare function build(): unknown;
export default build();
",
            ),
            (
                "first-function.ts",
                "export function helper() {}
declare function build(): unknown;
export default build();
",
            ),
            ("exports.js", "exports.first = function () {};\nexports.second = function second() {};\n"),
            (
                "use.ts",
                "import client from './first-function';
import made from './first-class';
export const bare = client;
export const member = made.make;
",
            ),
            (
                "use.js",
                "const named = require('./exports');
const whole = named;
const second = named.second;
module.exports = { whole, second };
",
            ),
        ]);
        for (file, name) in [("use.ts", "bare"), ("use.ts", "member"), ("use.js", "whole"), ("use.js", "second")] {
            assert_eq!(alias_targets(&p, file, name), Vec::<String>::new(), "{file}: {name}");
        }
    }),
];
