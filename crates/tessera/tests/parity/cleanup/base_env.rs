use std::path::Path;

use super::FORK_COMMIT;

pub fn base_env(root: &Path, corpus_commit: &str) -> Vec<(String, String)> {
    let at = |rel: &str| root.join(rel).display().to_string();
    vec![
        (
            "PATH".to_string(),
            format!("{}:{}", at("tool-bin"), std::env::var("PATH").unwrap_or_default()),
        ),
        (
            "TMPDIR".to_string(),
            std::env::temp_dir().display().to_string(),
        ),
        ("HOME".to_string(), at("home")),
        ("LC_ALL".to_string(), "C".to_string()),
        ("PARITY_WORK".to_string(), at("work")),
        ("CORPUS_SOURCE".to_string(), at("fixture/corpus")),
        ("CORPUS_COMMIT".to_string(), corpus_commit.to_string()),
        ("LARGE_CORPUS_SOURCE".to_string(), at("fixture/corpus")),
        ("LARGE_CORPUS_COMMIT".to_string(), corpus_commit.to_string()),
        ("LARGE_NARROW".to_string(), "packages/kits/QueueKit".to_string()),
        ("LARGE_WIDE".to_string(), "packages/kits".to_string()),
        ("FORK_COMMIT".to_string(), FORK_COMMIT.to_string()),
        ("LANG_TEST_DIR".to_string(), at("lang_test")),
        ("FAKE_DIR".to_string(), root.display().to_string()),
    ]
}
