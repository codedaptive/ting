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
