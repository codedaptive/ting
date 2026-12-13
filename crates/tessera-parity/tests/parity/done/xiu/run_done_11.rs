//! The Done 11 check's Rust step (the Xiu contract, as
//! docs/MISSION-tessera-2026-10-30.md:120 names it): bin/done-11.sh runs it once as
//! `ccjin run --live tessera-parity-done-11` (jin.toml) on its answers.
//!
//! Ignored so the plain test run never needs a harness run's answers. `PARITY_DONE11_ANSWERS` names the ANSWERS
//! folder: `facts.tsv`, `list.json`, `calls/<case>.json`, `bytes/<case>/<repo-relative path>`,
//! `cli/<spec name>.out`, `cli/<spec name>.err` and `manifest/<digest key>.txt` (a missing `calls`, `bytes`, `cli` or
//! `manifest` folder or file reads as empty, and the rows that need it fail). It judges every requirement, renders the
//! report (render_done_11) with the `version` fact, writes it to `PARITY_DONE11_REPORT` when that is set, prints it,
//! and prints the summary line. It panics on an input error before the summary (a missing or unparseable `facts.tsv`
//! or `list.json`); after writing and printing, it fails when any requirement was judged FAIL (a diagnostic or
//! by-review row never is), so the receipt is red exactly then.

#[cfg(test)]
pub(crate) mod entry {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::done::fail_judged;
    use crate::done::xiu::{
        judge_candidates, judge_changed, judge_cli_forms, judge_index_writes, judge_listing, judge_stale, judge_symbol,
        judge_symbols_in, judge_unserved, judge_writes, listed_tools, read_facts, render_done_11, review_items,
        summary_line, XiuAnswers, XiuOutcome,
    };

    fn read(path: &Path) -> String {
        fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// Each file under `dir` as (path relative to `dir` with `/` separators, bytes), in name order; none when `dir`
    /// does not exist.
    fn files_under(dir: &Path) -> Vec<(String, Vec<u8>)> {
        let mut files = Vec::new();
        let mut pending = vec![dir.to_path_buf()];
        while let Some(folder) = pending.pop() {
            let Ok(entries) = fs::read_dir(&folder) else { continue };
            for entry in entries {
                let path = entry.unwrap_or_else(|e| panic!("{}: {e}", folder.display())).path();
                if path.is_dir() {
                    pending.push(path);
                } else {
                    let bytes = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                    let relative = path.strip_prefix(dir).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                    files.push((relative, bytes));
                }
            }
        }
        files.sort();
        files
    }

    /// The text of each file under `dir` whose path ends in `extension`, by that path without it.
    fn texts_by_stem(dir: &Path, extension: &str) -> BTreeMap<String, String> {
        files_under(dir)
            .into_iter()
            .filter_map(|(name, bytes)| {
                let stem = name.strip_suffix(extension)?.to_string();
                Some((stem, String::from_utf8_lossy(&bytes).into_owned()))
            })
            .collect()
    }

    fn load(answers: &Path) -> XiuAnswers {
        let facts = read_facts(&read(&answers.join("facts.tsv"))).unwrap_or_else(|e| panic!("{e}"));
        let bytes = files_under(&answers.join("bytes"))
            .into_iter()
            .filter_map(|(path, bytes)| {
                let (case, file) = path.split_once('/')?;
                Some(((case.to_string(), file.to_string()), bytes))
            })
            .collect();
        XiuAnswers {
            facts,
            list: read(&answers.join("list.json")),
            calls: texts_by_stem(&answers.join("calls"), ".json"),
            bytes,
            cli: texts_by_stem(&answers.join("cli"), ".out"),
            cli_err: texts_by_stem(&answers.join("cli"), ".err"),
            manifests: texts_by_stem(&answers.join("manifest"), ".txt"),
        }
    }

    harness_step!(harness_done_11,
        "a harness step: bin/done-11.sh runs it once on its ANSWERS folder");

    fn drive_step() {
        let folder = PathBuf::from(
            std::env::var("PARITY_DONE11_ANSWERS").expect("PARITY_DONE11_ANSWERS is not set: it names the answers folder"),
        );
        let answers = load(&folder);
        let listed = listed_tools(&answers.list).unwrap_or_else(|e| panic!("{e}"));
        let version = answers.facts.get("version").cloned().unwrap_or_else(|| panic!("facts.tsv has no version"));
        let verdicts: Vec<_> = [
            judge_listing(&listed),
            judge_cli_forms(&answers),
            judge_symbol(&answers),
            judge_candidates(&answers),
            judge_stale(&answers),
            judge_symbols_in(&answers),
            judge_changed(&answers),
            judge_unserved(&answers, &listed),
            judge_writes(&answers),
            judge_index_writes(&answers),
            review_items(),
        ]
        .concat();
        let report = render_done_11(&version, &verdicts);
        if let Ok(path) = std::env::var("PARITY_DONE11_REPORT") {
            fs::write(&path, &report).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
        println!("{report}");
        println!("{}", summary_line(&verdicts));
        fail_judged("done-11", verdicts.iter().filter(|verdict| verdict.outcome == XiuOutcome::Fail).count());
    }
}
