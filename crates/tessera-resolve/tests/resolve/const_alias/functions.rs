use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    // fork const-alias-flow.test.ts:272 "links a class's static method and arrow, never an instance method"
    ("zit_links_a_class_s_static_method_and_arrow_never_an_instance_method", || {
        let p = synthesized(&[
            (
                "m.ts",
                "export class C {
  static make() {}
  static arrow = () => 1;
  run() {}
}
export const make = C.make;
export const arrow = C.arrow;
export const run = C.run;
",
            ),
            ("use.ts", "import { C } from './m';\nexport const imported = C.make;\n"),
        ]);
        assert_rows(
            &p,
            &[
                ("m.ts", "make", &["m.ts:C::make"]),
                ("m.ts", "arrow", &["m.ts:C::arrow"]),
                ("m.ts", "run", &[]),
                ("use.ts", "imported", &["m.ts:C::make"]),
            ],
        );
    }),
    // fork const-alias-flow.test.ts:293 'links a bare function name, in a conditional or alone, in its file or imported'
    ("zit_links_a_bare_function_name_in_a_conditional_or_alone_in_its_file_or_imported", || {
        let p = synthesized(&[
            ("dev.ts", "export function devHandler() {}\n"),
            (
                "m.ts",
                "import { devHandler } from './dev';
function prodHandler() {}
const isDev = false;
export const handler = isDev ? devHandler : prodHandler;
export const renamed = prodHandler;
export const again = renamed;
",
            ),
        ]);
        assert_rows(
            &p,
            &[
                ("m.ts", "handler", &["dev.ts:devHandler", "m.ts:prodHandler"]),
                ("m.ts", "renamed", &["m.ts:prodHandler"]),
                ("m.ts", "again", &["m.ts:renamed"]),
            ],
        );
    }),
    // fork const-alias-flow.test.ts:310 'reads a `let` and a `var`, and an initializer too long for the index to keep'
    ("zit_reads_a_let_and_a_var_and_an_initializer_too_long_for_the_index_to_keep", || {
        let long = "a_condition_with_a_name_long_enough_to_push_the_initializer_past_what_the_index_keeps_of_it";
        let source = format!(
            "export const a = {{ f() {{}} }};
export const b = {{ g() {{}} }};
let viaLet = a.f;
var viaVar = b.g;
declare const {long}: boolean;
export const long = {long} ? a.f : b.g;
export const wrapped = {long}
  ? a.f
  : b.g;
export const closed = check(1) ? a.f : {long} ? b.g : a.f;
declare function check(n: number): boolean;
"
        );
        let p = synthesized(&[("m.ts", &source)]);
        assert_rows(
            &p,
            &[
                ("m.ts", "viaLet", &["m.ts:a::f"]),
                ("m.ts", "viaVar", &["m.ts:b::g"]),
                ("m.ts", "long", &["m.ts:a::f", "m.ts:b::g"]),
                ("m.ts", "wrapped", &["m.ts:a::f", "m.ts:b::g"]),
                ("m.ts", "closed", &["m.ts:a::f", "m.ts:b::g"]),
            ],
        );
    }),
];
