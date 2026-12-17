// codechi:test zut
use super::SEED_NONCE_KEY;

#[test]
fn the_key_is_the_forks() {
    // The fork's SEED_NONCE_KEY (project-registry.ts:408): a seeded index written by either reads the same row.
    assert_eq!(SEED_NONCE_KEY, "seed_nonce");
}
