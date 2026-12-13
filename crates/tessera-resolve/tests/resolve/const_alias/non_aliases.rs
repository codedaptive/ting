use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    // fork const-alias-flow.test.ts:436 'a member of a package, with a namesake in the project'
    ("zit_a_member_of_a_package_with_a_namesake_in_the_project", || {
        let p = synthesized(&[
            ("other.ts", "export function readFile() {}\n"),
            (
                "m.ts",
                "import * as fs from 'fs';
import { promises } from 'fs';
export const read = fs.readFile;
export const readAsync = promises.readFile;
",
            ),
        ]);
        for name in ["read", "readAsync"] {
            assert_eq!(alias_targets(&p, "m.ts", name), Vec::<String>::new(), "{name}");
        }
    }),
    // fork const-alias-flow.test.ts:450 'a call, a bind or a new, which are other things'
    ("zit_a_call_a_bind_or_a_new_which_are_other_things", || {
        let p = synthesized(&[(
            "m.ts",
            "export const a = { f() {} };
function make() { return a.f; }
export const called = a.f();
export const bound = a.f.bind(a);
export const built = make();
",
        )]);
        for name in ["called", "bound", "built"] {
            assert_eq!(alias_targets(&p, "m.ts", name), Vec::<String>::new(), "{name}");
        }
    }),
    // fork const-alias-flow.test.ts:462 'a function-local const, which is no node to link'
    ("zit_a_function_local_const_which_is_no_node_to_link", || {
        let p = synthesized(&[(
            "m.ts",
            "export const a = { f() {} };
export function run(a: { f(): void }) {
  const f = a.f;
  return f();
}
",
        )]);
        let run = p.nodes_named("run", "m.ts").remove(0);
        let heuristic: Vec<::shared_model::Edge> = p
            .store()
            .edges_out(&run.id, &[])
            .expect("read edges")
            .into_iter()
            .filter(|e| e.provenance == Some(Provenance::Heuristic))
            .collect();
        assert_eq!(heuristic, Vec::new());
    }),
    // fork const-alias-flow.test.ts:475 "a generated bundle's aliases"
    ("zit_a_generated_bundle_s_aliases", || {
        let p = synthesized(&[("app.min.js", "function b() {}\nvar a = b;\n")]);
        assert_eq!(alias_targets(&p, "app.min.js", "a"), Vec::<String>::new());
    }),
];
