//! Real indexed files shared by the Xiu Part B tests.

use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

use crate::indexed_repo::IndexedRepo;

pub const FILES: &[(&str, &str)] = &[
    ("src/lib.rs", "pub mod a;\npub mod b;\npub mod reach;\n#[cfg(test)] mod tests;\n"),
    ("src/a.rs", "pub fn helper(n: u32) {\n    if n > 0 { helper(n - 1); }\n}\n"),
    ("src/b.rs", "use crate::a::helper as h;\npub fn caller() { h(); }\n"),
    ("src/tests.rs", "#[cfg(test)]\nmod tests {\n    use crate::a::helper;\n    #[test]\n    fn test_helper_works() {\n        helper(1);\n    }\n}\n"),
    ("m.py", "def helper(n):\n    if n: helper(n - 1)\n"),
    ("alias.py", "from m import helper as h\ndef caller():\n    h(1)\n"),
    ("test_m.py", "from m import helper\ndef test_helper_ok():\n    helper(1)\n"),
    ("src/reach.rs", "pub fn target() {}\npub fn caller() { target(); }\n#[test]\nfn test_target() { target(); }\npub fn unused() {}\npub struct Foo;\nimpl std::fmt::Display for Foo {\n    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { Ok(()) }\n}\n"),
    ("reach.py", "def target():\n    pass\ndef caller():\n    target()\ndef test_target():\n    target()\ndef unused():\n    pass\nclass Foo:\n    def __str__(self):\n        return 'foo'\n"),
];

pub fn repo() -> IndexedRepo {
    IndexedRepo::new("xiu-b", FILES)
}

pub type Answer = fn(
    &IndexedProject,
    &Map<String, Value>,
    Option<::tool_support::checkpoint::BudgetedSync<'_>>,
) -> ToolResult;

pub fn answer(repo: &IndexedRepo, handler: Answer, args: Value) -> Value {
    let project = repo.project();
    let result = handler(&project, args.as_object().unwrap(), None);
    assert!(!result.is_error, "{}", result.content[0].text);
    serde_json::from_str(&result.content[0].text).unwrap()
}

pub fn assert_files(answer: &Value, paths: &[&str]) {
    let files = answer["files"].as_array().unwrap();
    assert_eq!(files.len(), paths.len(), "{answer}");
    for (file, path) in files.iter().zip(paths) {
        assert_eq!(file["file"], *path);
        assert_eq!(file["stale"], false);
        let hash = file["hash"].as_str().unwrap();
        assert_eq!(hash.len(), 64);
        assert!(hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    }
    assert!(answer["completeness"].is_object());
    assert!(answer["indexState"].is_array());
}
