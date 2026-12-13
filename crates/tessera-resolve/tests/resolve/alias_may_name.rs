use super::support::synth_index::SynthIndex;
use ::shared_model::NodeKind;

pub(crate) const CASES: &[crate::Case] = &[
    // Fork 4fdda779 __tests__/const-alias-flow.test.ts:500-514 and
    // src/resolution/const-alias-synthesizer.ts:242-254; src/db/queries.ts:1750-1762.
    ("zit_alias_gate_reads_indexed_signatures", || {
        let p = SynthIndex::new(
            &[
                ("app.ts", "import * as fns from './fns';\nexport const late = fns.join;\n"),
                ("fns.ts", "export function join() {}\nexport function split() {}\n"),
            ],
            true,
        );
        for (name, expected) in [("join", true), ("split", false)] {
            let defined: Vec<_> = p.store().nodes_by_file("fns.ts").unwrap().into_iter()
                .filter(|n| n.name == name && n.kind == NodeKind::Function)
                .collect();
            assert_eq!(defined.len(), 1, "{name}");
            assert_eq!(resolve_const_alias::alias_may_name(p.store(), &defined).unwrap(), expected, "{name}");
        }
    }),
];
