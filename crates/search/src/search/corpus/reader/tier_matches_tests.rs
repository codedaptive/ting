// codechi:test rit
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::Storage;

use super::open_tier_index::open_tier_index;
use super::tier_matches::tier_matches;
use ::shared::test_support::TempDir;
use crate::search::corpus::build_base::build_base;
use crate::search::corpus::sidecar_storage::sidecar_storage;

fn list(terms: &[&str]) -> Vec<String> {
    terms.iter().map(|t| t.to_string()).collect()
}

/// A tier file at `path` written by the Kit alone (`open_for_storage` + one `index_batch`): exactly `docs`, no
/// padding documents.
pub(super) fn kit_tier(path: &Path, docs: &[(String, Vec<String>)]) {
    let storage: Arc<dyn Storage> = Arc::new(sidecar_storage(path, 1.0).unwrap());
    let store = InvertedIndexStore::open_for_storage(&storage).unwrap();
    let items: Vec<(&str, &[String])> = docs
        .iter()
        .map(|(id, tokens)| (id.as_str(), tokens.as_slice()))
        .collect();
    assert!(store.index_batch(&items).unwrap().is_empty());
}

#[test]
fn each_list_is_any_of_its_terms_and_the_lists_intersect() {
    let dir = TempDir::new("tier-matches");
    let path = dir.join("t.db");
    let docs = [
        ("n1", "f", list(&["get", "user"])),
        ("n2", "f", list(&["getter", "user"])),
        ("n3", "f", list(&["get", "name"])),
    ];
    build_base(&path, &docs, &mut || {}).unwrap();
    let tier = open_tier_index(&path).unwrap().unwrap();
    let found = tier_matches(&tier, &[list(&["get", "getter"]), list(&["user"])]);
    assert_eq!(found, HashSet::from(["n1".to_string(), "n2".to_string()]));
    assert!(tier_matches(&tier, &[list(&["name"]), list(&["user"])]).is_empty());
    assert!(tier_matches(&tier, &[]).is_empty());
}

#[test]
fn a_term_in_every_document_matches_every_document_though_its_impact_is_zero() {
    let dir = TempDir::new("tier-matches-zero-impact");
    let path = dir.join("t.db");
    // 300 documents all holding "common": idf ln(1 + 0.5/300.5) quantizes to impact 0 with no padding.
    let docs: Vec<(String, Vec<String>)> = (0..300)
        .map(|i| {
            let mut tokens = list(&["common"]);
            if i % 30 == 0 {
                tokens.push("rare".to_string());
            }
            (format!("n{i:03}"), tokens)
        })
        .collect();
    kit_tier(&path, &docs);
    let tier = open_tier_index(&path).unwrap().unwrap();
    let every: HashSet<String> = docs.iter().map(|(id, _)| id.clone()).collect();
    let rare: HashSet<String> = (0..300)
        .step_by(30)
        .map(|i| format!("n{i:03}"))
        .collect();
    assert_eq!(tier_matches(&tier, &[list(&["common"])]), every);
    assert_eq!(
        tier_matches(&tier, &[list(&["common"]), list(&["rare"])]),
        rare
    );
}
