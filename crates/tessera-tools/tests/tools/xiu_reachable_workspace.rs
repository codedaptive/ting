use ::tool_orphans::handlers::reachable::answer_reachable;
use serde_json::json;

use crate::indexed_repo::IndexedRepo;
use crate::xiu_b_fixture::answer;

fn zit_xiu_reachable_workspace_boundary() {
    let repo = IndexedRepo::new("xiu-workspace", &[
        ("Cargo.toml", "[workspace]\nmembers = [\"a\", \"b\"]\nresolver = \"2\"\n"),
        ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\na = { path = \"../a\" }\n"),
        ("a/src/lib.rs", "pub fn external_target() {}\npub fn internal_target() {}\npub fn local() { internal_target(); }\n"),
        ("b/src/lib.rs", "pub fn outside() { a::external_target(); }\n"),
    ]);
    for (id, outside) in [("a/src/lib.rs::external_target", true), ("a/src/lib.rs::internal_target", false)] {
        let result = answer(&repo, answer_reachable, json!({"symbol":id}));
        assert_eq!(result["from_outside"], outside, "{id}, by: {}", result["by"]);
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        zit_xiu_reachable_workspace_boundary,
    );
}
