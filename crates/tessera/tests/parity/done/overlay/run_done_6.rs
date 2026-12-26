#[cfg(test)]
mod entry {
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::done::overlay::{
        judge_answers, judge_base_isolated, judge_base_untouched, judge_fold, judge_no_copy, judge_overlay_bound,
        judge_own_commit, read_file_stamps, read_index_state, read_meta, read_state_listing, LayerEntry,
    };
    use crate::done::{fail_judged, render_assertions, Assertion};

    fn read(ev: &Path, name: &str) -> String {
        let path = ev.join(name);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    fn lines(ev: &Path, name: &str) -> Vec<String> {
        read(ev, name).lines().filter(|line| !line.trim().is_empty()).map(String::from).collect()
    }

    fn keyed(ev: &Path, name: &str, key: &str) -> String {
        let prefix = format!("{key} ");
        lines(ev, name)
            .iter()
            .find_map(|line| line.strip_prefix(&prefix).map(String::from))
            .unwrap_or_else(|| panic!("{name}: no `{key}` line"))
    }

    fn changed(ev: &Path) -> Vec<(char, String)> {
        lines(ev, "changed.txt")
            .iter()
            .map(|line| match line.split_once('\t').map(|(kind, path)| (kind.parse::<char>(), path)) {
                Some((Ok(kind), path)) => (kind, path.to_string()),
                _ => panic!("changed.txt: not `<A|M|D>\\t<path>`: {line:?}"),
            })
            .collect()
    }

    fn number(name: &str, value: &str) -> u64 {
        value.trim().parse().unwrap_or_else(|_| panic!("{name}: {value:?} is not a number"))
    }

    fn read_layers(ev: &Path) -> Vec<LayerEntry> {
        read_index_state(&read(ev, "status.json")).unwrap_or_else(|e| {
            eprintln!("status.json: {e}");
            Vec::new()
        })
    }

    fn own_bound(ev: &Path, changed: &[(char, String)], generation: Option<u64>) -> Assertion {
        let Some(dir) = generation.map(|g| format!("own/ccting-own-{g}.db")).filter(|dir| ev.join(dir).is_dir()) else {
            return Assertion {
                id: "6a2".into(),
                pass: false,
                evidence: format!(
                    "no own generation store in the evidence (generation {})",
                    generation.map_or_else(|| "none".to_string(), |g| g.to_string())
                ),
                owner: "sync".into(),
                site: "crates/index/src/overlay/build_overlay.rs:35".into(),
            };
        };
        let bytes = format!("{dir}/bytes.txt");
        judge_overlay_bound(
            changed,
            &lines(ev, &format!("{dir}/files.txt")),
            &lines(ev, &format!("{dir}/tombstones.txt")),
            number("pages.txt", &keyed(ev, "pages.txt", "base")),
            number(&bytes, &read(ev, &bytes)),
        )
    }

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

    #[test]
    #[ignore = "a harness step: bin/done-6.sh runs it once"]
    fn harness_done_6() {
        let ev = PathBuf::from(
            std::env::var("PARITY_DONE_6_EVIDENCE")
                .expect("PARITY_DONE_6_EVIDENCE is not set: it names the evidence folder bin/done-6.sh wrote"),
        );
        let ev = ev.as_path();
        let listing = |name: &str| read_state_listing(&read(ev, name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let stamps = |name: &str| read_file_stamps(&read(ev, name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let layers = read_layers(ev);
        let mut assertions = vec![
            judge_no_copy(
                &layers,
                read(ev, "base-commit.txt").trim(),
                &listing("base-state.tsv"),
                &listing("own-state.tsv"),
                &listing("state.tsv"),
            ),
            own_bound(ev, &changed(ev), layers.first().and_then(|layer| layer.generation)),
            judge_base_untouched(&stamps("stamps-init.txt"), &stamps("stamps-before.txt")),
        ];
        let (worktree_root, fresh_root) = (keyed(ev, "roots.txt", "worktree"), keyed(ev, "roots.txt", "fresh"));
        assertions.extend(judge_answers(&answers(ev), &worktree_root, &fresh_root));
        assertions.push(judge_own_commit(&answers(ev), read(ev, "worktree-head.txt").trim()));
        assertions.push(judge_base_isolated(&read(ev, "answers/base/query-added.txt")));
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
