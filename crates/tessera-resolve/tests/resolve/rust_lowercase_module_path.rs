//! Rust module-path calls must not guess a same-named method on another type.

use crate::support::e2e::Graph;

const WORKSPACE: &str = "[workspace]\nmembers = [\"apps/cli\", \"packages/corpus\"]\n";
const APP: &str = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n";
const CORPUS: &str = "[package]\nname = \"corpus\"\nversion = \"0.1.0\"\n";

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_std_fs_remove_file_does_not_bind_to_another_crates_associated_function", || {
        // Fork name-matcher.ts:24408, :25221-25225; corpus harness_memory.rs:27,1305-1307.
        let g = Graph::index(&[
            ("Cargo.toml", WORKSPACE),
            ("apps/cli/Cargo.toml", APP),
            ("packages/corpus/Cargo.toml", CORPUS),
            ("apps/cli/src/commands/harness_memory.rs", r#"use std::fs;
use std::path::Path;

fn disable(hook_path: &Path) -> Result<(), String> {
    if hook_path.exists() {
        fs::remove_file(&hook_path)
            .map_err(|e| format!("remove hook script: {e}"))?;
    }
    Ok(())
}
"#),
            ("packages/corpus/src/engine/inverted_index_store.rs", r#"pub struct IngestPostingsShard {
    path: String,
}
impl IngestPostingsShard {
    pub fn remove_file(path: &str) {
        let _ = std::fs::remove_file(path);
    }
}
"#),
        ]);
        assert_eq!(g.named("remove_file"), ["method IngestPostingsShard::remove_file"]);
        assert_eq!(g.call_targets("apps/cli/src/commands/harness_memory.rs", "disable"), Vec::<String>::new());
    }),
    ("rit_capitalized_type_path_keeps_associated_function", || {
        // Fork name-matcher.ts:24408, :25107-25175, :25221-25225.
        let g = Graph::index(&[
            ("Cargo.toml", APP),
            ("src/lib.rs", r#"struct Shard;
impl Shard {
    fn remove_file(path: &str) {}
}
fn disable(p: &str) { Shard::remove_file(p); }
"#),
        ]);
        assert_eq!(g.call_targets("src/lib.rs", "disable"), ["Shard::remove_file"]);
    }),
    ("rit_lowercase_project_module_path_keeps_free_function", || {
        // Fork name-matcher.ts:24408, :25221-25225 (the method guess only).
        let g = Graph::index(&[
            ("Cargo.toml", APP),
            ("src/lib.rs", "mod util;\nfn caller() { util::take(); }\n"),
            ("src/util.rs", "pub fn take() {}\n"),
        ]);
        assert_eq!(g.call_targets("src/lib.rs", "caller"), ["take"]);
    }),
];
