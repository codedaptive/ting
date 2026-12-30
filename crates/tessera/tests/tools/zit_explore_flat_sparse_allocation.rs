// codechi:test zit
use ::tool_explore::handlers::explore::handle_explore;
use serde_json::json;

use super::indexed_repo::IndexedRepo;
use super::partial_folder::git;

#[test]
fn zit_explore_gives_flat_sparse_file_slot_to_held_source() {
    let repo = IndexedRepo::new(
        "explore-flat-sparse-allocation",
        &[
            ("inside/held.ts", "export function heldFlow() { return 17; }\n"),
            (
                "outside/left.ts",
                "export function leftFlow() { return 23; }\nexport function leftExtra() { return leftFlow(); }\nexport function leftCaller() { return leftFlow(); }\n",
            ),
        ],
    );
    git(repo.root(), &["init", "-q"]);
    git(repo.root(), &["add", "inside/held.ts", "outside/left.ts"]);
    git(
        repo.root(),
        &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture"],
    );
    let project = repo.project();
    let query = "leftFlow leftExtra leftCaller heldFlow";
    let args = json!({"query": query, "maxFiles": 1});
    let full = handle_explore(&project, args.as_object().unwrap(), None);
    assert!(!full.is_error, "{:?}", full.content);
    assert!(full.content[0].text.contains("**`outside/left.ts`**"), "{}", full.content[0].text);
    let both = handle_explore(&project, json!({"query": query, "maxFiles": 2}).as_object().unwrap(), None);
    assert!(!both.is_error, "{:?}", both.content);
    assert!(both.content[0].text.contains("**`inside/held.ts`**"), "{}", both.content[0].text);

    git(repo.root(), &["sparse-checkout", "set", "inside"]);
    assert!(repo.root().join("inside/held.ts").exists());
    assert!(!repo.root().join("outside/left.ts").exists());
    let sparse = handle_explore(&project, args.as_object().unwrap(), None);
    assert!(!sparse.is_error, "{:?}", sparse.content);
    let text = &sparse.content[0].text;
    assert!(text.contains("**`inside/held.ts`**"), "{text}");
    assert!(text.contains("export function heldFlow() { return 17; }"), "{text}");
    assert!(!text.contains("export function leftFlow() { return 23; }"), "{text}");
}

#[test]
fn zit_explore_flat_sparse_contract_flow_omits_left_out_steps() {
    let repo = IndexedRepo::new(
        "explore-sparse-flow",
        &[
            ("inside/start.ts", "import { middleFlow } from '../outside/middle';\nexport function beginFlow() { return middleFlow(); }\n"),
            ("outside/middle.ts", "import { completeFlow } from '../inside/end';\nexport function middleFlow() { return completeFlow(); }\n"),
            ("inside/end.ts", "export function completeFlow() { return 3; }\n"),
        ],
    );
    git(repo.root(), &["init", "-q"]);
    git(repo.root(), &["add", "inside", "outside"]);
    git(repo.root(), &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture"]);
    let project = repo.project();
    let args = json!({"query": "beginFlow completeFlow"});
    let full = handle_explore(&project, args.as_object().unwrap(), None);
    assert!(!full.is_error, "{:?}", full.content);
    assert!(full.content[0].text.contains("middleFlow (outside/middle.ts:"), "{}", full.content[0].text);

    git(repo.root(), &["sparse-checkout", "set", "inside"]);
    let sparse = handle_explore(&project, args.as_object().unwrap(), None);
    assert!(!sparse.is_error, "{:?}", sparse.content);
    let text = &sparse.content[0].text;
    assert!(text.contains("beginFlow (inside/start.ts:"), "{text}");
    assert!(text.contains("completeFlow (inside/end.ts:"), "{text}");
    assert!(!text.contains("middleFlow (outside/middle.ts:"), "{text}");
}

#[test]
fn zit_explore_flat_sparse_contract_blast_omits_left_out_callers() {
    let repo = IndexedRepo::new(
        "explore-sparse-blast",
        &[
            ("inside/target.ts", "export function targetFlow() { return 1; }\n"),
            ("inside/caller.ts", "import { targetFlow } from './target';\nexport function heldCaller() { return targetFlow(); }\n"),
            ("outside/caller.ts", "import { targetFlow } from '../inside/target';\nexport function leftCaller() { return targetFlow(); }\n"),
            ("outside/next.ts", "import { leftCaller } from './caller';\nexport function nextCaller() { return leftCaller(); }\n"),
        ],
    );
    git(repo.root(), &["init", "-q"]);
    git(repo.root(), &["add", "inside", "outside"]);
    git(repo.root(), &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture"]);
    let project = repo.project();
    let args = json!({"query": "targetFlow"});
    let full = handle_explore(&project, args.as_object().unwrap(), None);
    assert!(!full.is_error, "{:?}", full.content);
    let blast = full.content[0].text.split("**Blast radius").nth(1).unwrap();
    let blast = blast.split("\n\n").nth(1).unwrap();
    assert!(blast.contains("outside/caller.ts"), "{blast}");
    let left_args = json!({"query": "leftCaller"});
    let full_left = handle_explore(&project, left_args.as_object().unwrap(), None);
    assert!(!full_left.is_error, "{:?}", full_left.content);
    assert!(full_left.content[0].text.contains("- `leftCaller` (outside/caller.ts:"), "{}", full_left.content[0].text);

    git(repo.root(), &["sparse-checkout", "set", "inside"]);
    let sparse = handle_explore(&project, args.as_object().unwrap(), None);
    assert!(!sparse.is_error, "{:?}", sparse.content);
    let blast = sparse.content[0].text.split("**Blast radius").nth(1).unwrap();
    let blast = blast.split("\n\n").nth(1).unwrap();
    assert!(blast.contains("inside/caller.ts"), "{blast}");
    assert!(!blast.contains("outside/caller.ts"), "{blast}");
    assert!(blast.contains("2 callers"), "{blast}");
    let sparse_left = handle_explore(&project, left_args.as_object().unwrap(), None);
    assert!(!sparse_left.is_error, "{:?}", sparse_left.content);
    assert!(!sparse_left.content[0].text.contains("- `leftCaller` (outside/caller.ts:"), "{}", sparse_left.content[0].text);
}

#[test]
fn zit_explore_flat_sparse_contract_summary_omits_left_out_files() {
    let repo = IndexedRepo::new(
        "explore-sparse-summary",
        &[
            ("inside/held.ts", "export function anchor() { return 1; }\n"),
            ("outside/left.ts", "export function leftFlow() { return 2; }\n"),
        ],
    );
    git(repo.root(), &["init", "-q"]);
    git(repo.root(), &["add", "inside", "outside"]);
    git(repo.root(), &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture"]);
    let project = repo.project();
    let args = json!({"query": "leftFlow"});
    let full = handle_explore(&project, args.as_object().unwrap(), None);
    assert!(!full.is_error, "{:?}", full.content);
    assert!(full.content[0].text.contains("Found 1 symbol across 1 file."), "{}", full.content[0].text);

    git(repo.root(), &["sparse-checkout", "set", "inside"]);
    let sparse = handle_explore(&project, args.as_object().unwrap(), None);
    assert!(!sparse.is_error, "{:?}", sparse.content);
    let text = &sparse.content[0].text;
    assert!(text.contains("Found 0 symbols across 0 files."), "{text}");
}

#[test]
fn zit_explore_flat_sparse_contract_unknown_keeps_slot_as_not_read() {
    let repo = IndexedRepo::new(
        "explore-sparse-unknown",
        &[("src/unknown.ts", "export function unknownFlow() { return 7; }\n")],
    );
    git(repo.root(), &["init", "-q"]);
    let project = repo.project();
    let args = json!({"query": "unknownFlow", "maxFiles": 1});
    let full = handle_explore(&project, args.as_object().unwrap(), None);
    assert!(!full.is_error, "{:?}", full.content);
    assert!(full.content[0].text.contains("**`src/unknown.ts`**"), "{}", full.content[0].text);
    std::fs::write(repo.root().join(".git/config"), "[broken\n").unwrap();
    use ::repo_state::Vcs;
    let result = ::shared::git::default_vcs().working_copy_root(repo.root());
    assert!(matches!(result, Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)), "{result:?}");

    let unknown = handle_explore(&project, args.as_object().unwrap(), None);
    assert!(!unknown.is_error, "{:?}", unknown.content);
    let text = &unknown.content[0].text;
    assert!(text.contains("**`src/unknown.ts`**"), "{text}");
    assert!(text.contains("not read: version control did not answer whether the sparse folder holds this path"), "{text}");
    assert!(!text.contains("export function unknownFlow() { return 7; }"), "{text}");
    assert!(!text.contains("budget-clusters"), "{text}");
}
