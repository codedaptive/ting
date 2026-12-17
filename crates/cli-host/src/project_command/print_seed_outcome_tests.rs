// codechi:test rit
use super::print_seed_outcome::print_seed_outcome;
use ::builder::SeedOutcome;
use ::cli_support::ASCII_GLYPHS;
use std::path::Path;

#[test]
fn each_outcome_prints_its_line_and_returns_its_code() {
    let rows = [
        (SeedOutcome::Seeded { root: "/w/a".into() }, 0, "[OK] Seeded /w/a\n", ""),
        (SeedOutcome::AlreadyIndexed { root: "/w/a".into() }, 0, "[OK] /w/a already has an index\n", ""),
        (SeedOutcome::NoSibling, 3, "[i] Could not seed /w/b: no sibling worktree has an index\n", ""),
        (SeedOutcome::Failed { message: "disk full".into() }, 1, "", "[ERR] Could not seed /w/b: disk full\n"),
    ];
    for (outcome, code, expected_out, expected_err) in rows {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = print_seed_outcome(&outcome, Path::new("/w/b"), &ASCII_GLYPHS, &mut out, &mut err);
        let printed = (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
        assert_eq!(printed, (code, expected_out.to_string(), expected_err.to_string()), "{outcome:?}");
    }
}
