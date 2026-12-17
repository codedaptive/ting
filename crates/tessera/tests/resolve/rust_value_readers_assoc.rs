// codechi:test zit
//! Fork name-matcher.ts:12570-12597 (4fdda779): outside associated calls name their
//! owner only for constructors, leaving other receiver calls to the name path.

use crate::support::e2e::Graph;

const FILES: &[(&str, &str)] = &[(
    "src/lib.rs",
    r#"use std::sync::Arc;
use std::fs::File;

struct A;
impl A {
    fn method(&self) {}
}
struct B;
impl B {
    fn method(&self) {}
}
fn cloned(b: Arc<B>) {
    let a = Arc::clone(&b);
    a.method();
}
fn opened(p: &str) {
    let a = File::open(p)?;
    a.method();
}
"#,
)];

#[test]
fn rit_assoc_arc_clone_leaves_the_receiver_to_the_name_guess() {
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/lib.rs", "cloned"), ["src/lib.rs@6"]);
}

#[test]
fn rit_assoc_outside_open_keeps_the_receiver_outside_the_project() {
    let g = Graph::index(FILES);
    assert!(g.calls_at("src/lib.rs", "opened").is_empty());
}
