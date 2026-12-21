use super::named_state_completeness::named_state_completeness;
use ::store::IndexCompletion::{Complete, Incomplete, Unrecorded};
use ::store::{LayerId, LayerState};
use ::tool_support::completeness::{CompletenessReason, ReasonKind};

#[test]
fn named_state_completeness_lists_only_unfinished_folders_in_stack_order() {
    let state = |path: &str, completion| LayerState {
        layer: LayerId::new(path), recorded_revision: None, writes: 0, completion,
    };
    for (top, base, detail) in [
        (Complete, Complete, None),
        (Complete, Incomplete, Some("the index's last build or sync did not finish in /base")),
        (Unrecorded, Incomplete, Some("the index's last build or sync did not finish in /wt, /base")),
    ] {
        let states = [state("/wt/.ccting/index.db", top), state("/base/.ccting/index.db", base)];
        assert_eq!(
            named_state_completeness(&states).map(|c| c.reasons),
            detail.map(|text| vec![CompletenessReason { kind: ReasonKind::IncompleteIndex, detail: text.into() }]),
            "{top:?}, {base:?}"
        );
    }
}
