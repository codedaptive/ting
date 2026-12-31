use ::store::{LayerId, LayerState, StateRead};

use super::one_state_answer::OneStateAnswer;
use crate::completeness::{layer_folder, reason_details, Completeness, ReasonKind};

pub fn stale_layer_answer(behind: &LayerId, states: Vec<LayerState>, judged: bool) -> StateRead<OneStateAnswer> {
    let catching_up = catching_up(behind, &states);
    let tail = format!("The {catching_up}, so it has no answer yet: call again shortly.");
    let completeness = judged.then(|| {
        let mut not_run = Completeness::default();
        not_run.add(reason_details(ReasonKind::NotRun, 0, &[&format!("the {catching_up}")]));
        not_run
    });
    StateRead::Read { value: OneStateAnswer::StaleLayerGuidance { tail, completeness }, states }
}

fn catching_up(behind: &LayerId, states: &[LayerState]) -> String {
    let under = states.iter().skip_while(|state| state.layer != *behind).nth(1);
    let revision = match under.and_then(|state| state.recorded_revision.as_deref()) {
        Some(rev) if !rev.is_empty() => format!(" {rev}"),
        _ => String::new(),
    };
    format!(
        "index layer for {} is being brought up to date over its base's new revision{revision}",
        layer_folder(behind.path()).display()
    )
}
