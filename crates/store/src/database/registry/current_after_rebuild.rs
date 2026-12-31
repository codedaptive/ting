use super::rebuild_candidate::RebuildCandidate;
use super::rebuild_choice::RebuildChoice;

pub(super) fn current_after_rebuild(candidates: &[RebuildCandidate]) -> RebuildChoice {
    let current = candidates.iter()
        .filter(|candidate| candidate.finished && candidate.pins_adopted)
        .map(|candidate| candidate.generation)
        .max();
    let mut discard: Vec<_> = candidates.iter()
        .filter(|candidate| !candidate.finished && Some(candidate.generation) > current)
        .map(|candidate| candidate.generation)
        .collect();
    discard.sort_unstable();
    RebuildChoice { current, discard }
}
