use super::{RequiredChain, RequiredStep};
use crate::Revision;

type LayersRecord = (String, Option<String>, Vec<(Option<String>, String)>);

impl RequiredChain {
    pub fn from_record(text: &str) -> Option<RequiredChain> {
        match text {
            "flat" => return Some(Self::Flat),
            "own" => return Some(Self::OwnLayer),
            _ => {}
        }
        let (head, branch, rows): LayersRecord = serde_json::from_str(text).ok()?;
        let chain = Self::Layers {
            head: Revision(head),
            branch,
            steps: rows.into_iter().map(|(branch, commit)| RequiredStep {
                branch,
                commit: Revision(commit),
            }).collect(),
        };
        (chain.to_record() == text).then_some(chain)
    }
}
