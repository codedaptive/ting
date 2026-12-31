// codechi:test zit
//! `like_gate_rejects`: the fork's LIKE gate (queries.ts:2234-2240): an ASCII letters-and-digits text in no
//! lowercased name and no `[a-z0-9]` run of a qualified name can match nothing.

use super::like_gate_rejects::like_gate_rejects;
use super::rank_fixture::{catalog, node};

#[test]
fn an_ascii_word_in_no_name_or_qualified_run_is_rejected() {
    let catalog = catalog(&[node("1", "signInWithGoogle", "src/auth.rs")]);
    assert!(like_gate_rejects(&catalog, "qqqq"));
    // In a lowered name, whatever its case.
    assert!(!like_gate_rejects(&catalog, "SignIn"));
    assert!(!like_gate_rejects(&catalog, "withgoo"));
    // In a run of the qualified name `src/auth.rs::signInWithGoogle`.
    assert!(!like_gate_rejects(&catalog, "auth"));
}

#[test]
fn a_text_that_is_not_only_ascii_letters_and_digits_is_never_rejected() {
    let catalog = catalog(&[node("1", "abxc", "a.rs")]);
    assert!(!like_gate_rejects(&catalog, "zz_z"));
    assert!(!like_gate_rejects(&catalog, "zz z"));
    assert!(!like_gate_rejects(&catalog, "zé"));
    assert!(!like_gate_rejects(&catalog, ""));
}
