use crate::done::lineage::LineageRun;

pub(crate) fn run(name: &str, facts: &[(&str, &str)]) -> LineageRun {
    LineageRun {
        name: name.into(),
        facts: facts.iter().map(|&(key, value)| (key.into(), value.into())).collect(),
        steps: vec![],
        guidance: vec![],
        ninth: vec![],
        parent_moves: vec![],
    }
}
