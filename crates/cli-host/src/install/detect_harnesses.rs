use super::{find_on_path::find_on_path, harness::Harness};
use std::path::Path;

pub fn detect_harnesses(home: &Path, path_var: Option<&str>) -> Vec<Harness> {
    Harness::ALL.into_iter().filter(|harness| match harness {
        Harness::Claude => home.join(".claude.json").exists() || home.join(".claude").exists(),
        Harness::Codex => home.join(".codex").exists(),
        Harness::Grok => home.join(".grok").exists() || find_on_path(path_var, "grok").is_some(),
    }).collect()
}
