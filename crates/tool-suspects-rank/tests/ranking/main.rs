use std::cell::RefCell;
use std::collections::BTreeMap;
use tool_suspects_rank::*;

#[derive(Default)]
struct Facts {
    std_method: bool,
    definitions: usize,
    imports: Vec<String>,
    members: Vec<(String, String)>,
    calls: RefCell<BTreeMap<String, usize>>,
}

impl Facts {
    fn count(&self, key: String) {
        *self.calls.borrow_mut().entry(key).or_default() += 1;
    }
}

impl SuspectFacts for Facts {
    fn is_std_method(&self, _: &str, _: &str) -> bool {
        self.std_method
    }
    fn cargo_crate_map(&self) -> Vec<(String, String)> {
        self.count("cargo".into());
        self.members.clone()
    }
    fn definitions(&self, name: &str, language: &str) -> usize {
        self.count(format!("defs:{language}:{name}"));
        self.definitions
    }
    fn imports(&self, file: &str) -> Vec<String> {
        self.count(format!("imports:{file}"));
        self.imports.clone()
    }
}

fn row() -> CandidateRow {
    CandidateRow {
        caller_id: "caller".into(),
        caller_name: "call".into(),
        caller_file: "Sources/A/main.swift".into(),
        caller_language: "swift".into(),
        line: Some(10),
        ref_name: Some("f".into()),
        resolved_by: "exact-match".into(),
        confidence: 1.0,
        target_id: "target".into(),
        target_name: "f".into(),
        target_qualified_name: "T::f".into(),
        target_kind: "method".into(),
        target_file: "Sources/B/file.swift".into(),
        target_line: 4,
        target_language: "swift".into(),
    }
}

fn missing(row: CandidateRow, facts: &Facts) -> bool {
    rank_suspects([row], facts, &SuspectOptions::default())[0]
        .flags
        .contains(&SuspectFlag::MissingImport)
}

mod imports;
mod scores;

mod ordering;
