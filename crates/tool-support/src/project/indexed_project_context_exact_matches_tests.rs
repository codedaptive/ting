// codechi:test zit
use super::test_project::{TestProject,node};use ::shared::NodeKind;
use ::shared::Language;
#[test] fn rit_context_exact_names_fold_ascii_and_keep_their_scored_nodes() {
 let dir=TestProject::with_rows("context-exact",&[node("Alpha",NodeKind::Class,"src/a.rs",Language::Rust)],&[],&[],false);let p=dir.open();
 let hits=p.context_exact_matches(&["alpha".into()],&[NodeKind::Class],8).unwrap();assert_eq!(hits[0].node.name,"Alpha");assert_eq!(hits[0].score,21.0);
 assert!(p.context_exact_matches(&["alpha".into()],&[NodeKind::Function],8).unwrap().is_empty());
}
