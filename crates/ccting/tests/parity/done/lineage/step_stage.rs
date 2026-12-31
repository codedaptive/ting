pub fn step_stage(answer: &str) -> Option<(String, bool)> {
    let mut segments = answer.splitn(4, '/');
    let (_run, case, step, _query) = (segments.next()?, segments.next()?, segments.next()?, segments.next()?);
    let (step, fresh) = step.strip_suffix("-fresh").map_or((step, false), |stem| (stem, true));
    Some((format!("{case}/{step}"), fresh))
}
