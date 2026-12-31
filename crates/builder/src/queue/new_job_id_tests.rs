// codechi:test zut
use std::collections::HashSet;

use super::new_job_id::new_job_id;

#[test]
fn ids_are_32_lowercase_hex_and_distinct() {
    let ids: Vec<String> = (0..200).map(|_| new_job_id("/r")).collect();
    for id in &ids {
        assert_eq!(id.len(), 32, "{id}");
        assert!(id.chars().all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)), "{id}");
    }
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len());
}
