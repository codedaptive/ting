//! The harness's normalise step, run by bin/run-harness.sh through
//! `ccjin run --live tessera-parity-normalise` (the check in jin.toml).
//!
//! Ignored so the plain test run never needs a harness run's files. Inputs come from the environment:
//! `PARITY_RAW` (the raw answers), `PARITY_OUT` (the goldens folder to write) and `PARITY_SUBST` (the run's
//! substitutions file, read_substitutions's format); optional `PARITY_SIDE` (default `fork`) picks the side's
//! substitutions (side_substitutions: Tessera's side also gets the known-differences spellings the normaliser maps).

#[cfg(test)]
pub(crate) mod entry {
    use std::fs;
    use std::path::PathBuf;

    use crate::normalise_answer_dir::normalise_answer_dir;
    use crate::side_substitutions::side_substitutions;

    fn var(name: &str) -> String {
        std::env::var(name)
            .unwrap_or_else(|_| panic!("{name} is not set: run bin/run-harness.sh, not this test"))
    }

    harness_step!(harness_normalise,
        "a harness step: bin/run-harness.sh sets PARITY_RAW, PARITY_OUT and PARITY_SUBST");

    fn drive_step() {
        let raw = PathBuf::from(var("PARITY_RAW"));
        let out = PathBuf::from(var("PARITY_OUT"));
        let subst = fs::read_to_string(var("PARITY_SUBST")).expect("PARITY_SUBST is readable");
        let side = std::env::var("PARITY_SIDE").unwrap_or_else(|_| "fork".into());
        let subs = side_substitutions(&subst, &side).expect("the side's substitutions");
        let written = normalise_answer_dir(&raw, &out, &subs).expect("normalise the raw answers");
        println!(
            "parity: normalised {written} answers from {} into {}",
            raw.display(),
            out.display()
        );
        assert!(written > 0, "no raw answers under {}", raw.display());
    }
}
