//! split_core's rules the ZITs in done_core_verdict_tests.rs do not prove: a core answer one side lacks is judged,
//! never reported; reach answers (impact, blast) with the same entries in other wording are reported.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::difference::Difference;
use crate::split_core::split_core;

const BLAST_TEXT: &str = "pick — 2 symbols in 1 file
  references ← pick (apps/mootx01/Sources/MootInstallerCore/AgentPicker.swift:L44-L69) [depth 1]
  references ← resolveExplicit (apps/mootx01/Sources/MootInstallerCore/AgentPicker.swift:L73-L83) [depth 1]
";
const BLAST_MARKDOWN: &str = "**pick** — 2 symbols in 1 files

- `apps/mootx01/Sources/MootInstallerCore/AgentPicker.swift:L44-L69` — pick (references, depth 1)
- `apps/mootx01/Sources/MootInstallerCore/AgentPicker.swift:L73-L83` — resolveExplicit (references, depth 1)
";

fn differs(tool: &str) -> Difference {
    Difference::Differs { key: AnswerKey::new(tool, "q"), line: 1, left: String::new(), right: String::new() }
}

fn zut_split_core() {
    let missing = AnswerKey::new("search", "q");
    let reach = Some("same reach entries");
    for (case, diff, left, right, reason) in [
        ("core missing right", Difference::MissingRight { key: missing.clone() }, "**T** (enum)\nt.swift:4\n", "", None),
        ("core missing left", Difference::MissingLeft { key: missing.clone() }, "", "**T** (enum)\nt.swift:4\n", None),
        ("same impact entries", differs("impact"), "**a.rs:**\nx:1\n", "**Impact**\n**a.rs:**\nx:1\n", reach),
        ("same blast entries", differs("blast"), BLAST_TEXT, BLAST_MARKDOWN, reach),
    ] {
        let side = |text: &str| -> AnswerSet {
            if text.is_empty() { AnswerSet::new() } else { [(diff.key().clone(), text.to_string())].into_iter().collect() }
        };
        let (judged, reported) = split_core(vec![diff.clone()], &side(left), &side(right));
        match reason {
            Some(reason) => {
                assert!(judged.is_empty(), "{case}");
                assert_eq!(reported, vec![(diff.clone(), reason.to_string())], "{case}");
            }
            None => {
                assert_eq!(judged, vec![diff.clone()], "{case}");
                assert!(reported.is_empty(), "{case}");
            }
        }
    }
}

case_table! {
    zut_split_core,
}
