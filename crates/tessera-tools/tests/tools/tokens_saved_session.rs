//! Shared real-index fixture and session observer for tokens-saved tool tests.
use std::any::Any;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{json, Value};
use server_core::allowlist::ToolAllowlist;
use server_core::anchor::RepoAnchor;
use server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use server_core::savings::SavingsSession;
use tool_explore::handlers::explore::{explore_definition, handle_explore};
use tool_explore::registry::explore_tool::ExploreTool;
use tool_nav::handlers::callers::{callers_definition, handle_callers, CallersTool};
use tool_nav::handlers::search::{handle_search, search_definition, SearchTool};
use tool_node::handlers::node::{handle_node, node_definition, NodeTool};
use tool_support::registry::project_tool::ProjectTool;

use super::indexed_repo::IndexedRepo;

pub type Credit = Vec<(String, String)>;
pub type Record = (PathBuf, String, u64, u64);

pub struct TestSavings {
    pub line_on: bool,
    seen: Mutex<HashSet<(String, String)>>,
    pub credits: Mutex<Vec<Credit>>,
    pub records: Mutex<Vec<Record>>,
}

impl TestSavings {
    pub fn new(line_on: bool) -> Self {
        Self { line_on, seen: Mutex::new(HashSet::new()), credits: Mutex::new(Vec::new()), records: Mutex::new(Vec::new()) }
    }
}

impl SavingsSession for TestSavings {
    fn counts(&self) -> bool { true }
    fn line_on(&self) -> bool { self.line_on }
    fn credit(&self, files: &[(String, String)]) -> Vec<String> {
        self.credits.lock().unwrap().push(files.to_vec());
        let mut seen = self.seen.lock().unwrap();
        files.iter().filter_map(|(path, hash)| {
            seen.insert((path.clone(), hash.clone())).then(|| path.clone())
        }).collect()
    }
    fn record(&self, folder: &Path, verb: &str, output_tokens: u64, baseline_tokens: u64) {
        self.records.lock().unwrap().push((folder.to_path_buf(), verb.to_string(), output_tokens, baseline_tokens));
    }
}

pub fn repo() -> &'static IndexedRepo {
    let padding = format!("// café {}\n", "x".repeat(8000));
    let files = [
        ("src/target.ts", format!("export function targetShared() {{ return 1; }}\n{padding}")),
        ("src/alpha.ts", format!("import {{ targetShared }} from './target';\nexport function alphaCaller() {{ return targetShared(); }}\n{padding}")),
        ("src/beta.ts", format!("import {{ targetShared }} from './target';\nexport function betaCaller() {{ return targetShared(); }}\n{padding}")),
    ];
    let refs: Vec<_> = files.iter().map(|(path, text)| (*path, text.as_str())).collect();
    IndexedRepo::shared("tokens-saved", &refs)
}

pub fn tool(name: &str) -> Box<dyn Tool> {
    match name {
        "search" => Box::new(SearchTool { project: ProjectTool { name: "search", definition: search_definition, answer: handle_search, worktree_notice: true } }),
        "callers" => Box::new(CallersTool { project: ProjectTool { name: "callers", definition: callers_definition, answer: handle_callers, worktree_notice: true } }),
        "node" => Box::new(NodeTool { project: ProjectTool { name: "node", definition: node_definition, answer: handle_node, worktree_notice: true } }),
        "explore" => Box::new(ExploreTool { project: ProjectTool { name: "explore", definition: explore_definition, answer: handle_explore, worktree_notice: true } }),
        _ => panic!("unknown tool {name}"),
    }
}

pub fn args(name: &str) -> Value {
    match name {
        "search" => json!({"query": "targetShared"}),
        "callers" => json!({"symbol": "targetShared"}),
        "node" => json!({"symbol": "targetShared"}),
        "explore" => json!({"query": "targetShared"}),
        _ => panic!("unknown tool {name}"),
    }
}

pub fn call(repo: &IndexedRepo, name: &str, args: Value, savings: Option<&TestSavings>) -> ToolResult {
    call_with_slot(repo, name, args, savings, &Mutex::new(None))
}

pub fn call_with_slot(
    repo: &IndexedRepo,
    name: &str,
    args: Value,
    savings: Option<&TestSavings>,
    slot: &Mutex<Option<Box<dyn Any + Send + Sync>>>,
) -> ToolResult {
    let call = ToolCall {
        project_path: repo.root().to_path_buf(),
        focus: Vec::new(),
        args: args.as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: repo.root().to_path_buf(), root: repo.root().to_path_buf(), common_dir: None },
        projects: repo.projects.clone(),
    };
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(slot, true, &allowlist);
    let result = match savings {
        Some(savings) => tool(name).call_in_session(&call, &session.with_savings(savings)),
        None => tool(name).call_in_session(&call, &session),
    }.unwrap();
    assert!(!result.is_error, "{name}: {:?}", result.content);
    result
}

pub fn baseline_chars(repo: &IndexedRepo, credit: &Credit) -> usize {
    credit.iter().map(|(path, _)| std::fs::read_to_string(repo.root().join(path)).unwrap().chars().count()).sum()
}

pub fn tokens(chars: usize) -> u64 { ((chars + 2) / 4).try_into().unwrap() }

pub fn answer_chars(result: &ToolResult) -> usize {
    result.content.iter().map(|item| item.text.chars().count()).sum()
}
