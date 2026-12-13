//! Done 6's Rust step (the overlay index): bin/done-6.sh runs it once as
//! `ccjin run --live tessera-parity-done-6` (jin.toml) on the evidence its drive gathered.
//!
//! Ignored so the plain test run never needs a drive's evidence. `PARITY_DONE_6_EVIDENCE` names the evidence folder
//! (bin/done-6.sh's header lists its files). It judges 6a1 and 6a2 (no copy of the base's index; the overlay bounded
//! to the changed paths), 6a3 (the base's files rows unchanged from init to just before the landing), 6b1 and 6b2
//! (the worktree answers, equal to a fresh index's), and 6c1 to 6c3 (the landing's write touched the landed files
//! only), prints render_assertions("done-6", ..) and writes the same text to `PARITY_DONE_6_VERDICT` when that is
//! set; its last line, `done-6: judged 8 assertions, <f> failed`, is the line the script takes as proof the step ran.
//! It panics on an input error before the summary; after writing and printing, it fails when any assertion FAILed.

#[cfg(test)]
pub(crate) mod entry {
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::done::overlay::{
        judge_answers, judge_base_untouched, judge_fold, judge_no_copy, judge_overlay_bound, read_file_stamps, read_meta,
        read_state_listing,
    };
    use crate::done::{fail_judged, render_assertions};

    fn read(ev: &Path, name: &str) -> String {
        let path = ev.join(name);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// The non-blank lines of an evidence file.
    fn lines(ev: &Path, name: &str) -> Vec<String> {
        read(ev, name).lines().filter(|line| !line.trim().is_empty()).map(String::from).collect()
    }

    /// The value after `<key> ` on the line of `name` that starts with it.
    fn keyed(ev: &Path, name: &str, key: &str) -> String {
        let prefix = format!("{key} ");
        lines(ev, name)
            .iter()
            .find_map(|line| line.strip_prefix(&prefix).map(String::from))
            .unwrap_or_else(|| panic!("{name}: no `{key}` line"))
    }

    /// EV/changed.txt: `<A|M|D>\t<path>` lines.
    fn changed(ev: &Path) -> Vec<(char, String)> {
        lines(ev, "changed.txt")
            .iter()
            .map(|line| match line.split_once('\t').map(|(kind, path)| (kind.parse::<char>(), path)) {
                Some((Ok(kind), path)) => (kind, path.to_string()),
                _ => panic!("changed.txt: not `<A|M|D>\\t<path>`: {line:?}"),
            })
            .collect()
    }

    fn bytes(ev: &Path, side: &str) -> u64 {
        let value = keyed(ev, "pages.txt", side);
        value.parse().unwrap_or_else(|_| panic!("pages.txt: {side} {value:?} is not a number"))
    }

    /// Every answers/worktree/<q>.txt in name order, with answers/fresh/<q>.txt.
    fn answers(ev: &Path) -> Vec<(String, String, String)> {
        let dir = ev.join("answers/worktree");
        let entries = fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        let mut names: Vec<String> = entries
            .map(|entry| entry.unwrap_or_else(|e| panic!("{}: {e}", dir.display())).file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".txt"))
            .collect();
        names.sort();
        names
            .into_iter()
            .map(|name| {
                let worktree = read(ev, &format!("answers/worktree/{name}"));
                let fresh = read(ev, &format!("answers/fresh/{name}"));
                (name.trim_end_matches(".txt").to_string(), worktree, fresh)
            })
            .collect()
    }

    harness_step!(harness_done_6,
        "a harness step: bin/done-6.sh runs it once");

    fn drive_step() {
        let ev = PathBuf::from(
            std::env::var("PARITY_DONE_6_EVIDENCE")
                .expect("PARITY_DONE_6_EVIDENCE is not set: it names the evidence folder bin/done-6.sh wrote"),
        );
        let ev = ev.as_path();
        let listing = |name: &str| read_state_listing(&read(ev, name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let stamps = |name: &str| read_file_stamps(&read(ev, name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut assertions = vec![
            judge_no_copy(&listing("base-state.tsv"), &listing("overlay-state.tsv"), read(ev, "overlay-kind.txt").trim()),
            judge_overlay_bound(
                &changed(ev),
                &lines(ev, "overlay-files.txt"),
                &lines(ev, "overlay-tombstones.txt"),
                bytes(ev, "base"),
                bytes(ev, "overlay"),
            ),
            judge_base_untouched(&stamps("stamps-init.txt"), &stamps("stamps-before.txt")),
        ];
        let (worktree_root, fresh_root) = (keyed(ev, "roots.txt", "worktree"), keyed(ev, "roots.txt", "fresh"));
        assertions.extend(judge_answers(&answers(ev), &worktree_root, &fresh_root));
        assertions.extend(judge_fold(
            &stamps("stamps-before.txt"),
            &stamps("stamps-after.txt"),
            &lines(ev, "landed.txt"),
            read(ev, "landed-head.txt").trim(),
            &read_meta(&read(ev, "base-meta-after.txt")),
        ));
        let verdict = render_assertions("done-6", &assertions);
        print!("{verdict}");
        if let Ok(path) = std::env::var("PARITY_DONE_6_VERDICT") {
            fs::write(&path, &verdict).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
        fail_judged("done-6", assertions.iter().filter(|assertion| !assertion.pass).count());
    }
}
