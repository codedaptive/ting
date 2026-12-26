use crate::done::RuleOutcome::{Fail, NotRun};
use crate::done::{render_verdicts, RuleVerdict};

use super::{compare_cell, level_tool_table, sparse_layout, LineageRun};

const PLAIN: &str = "Level 1 is the run's clone; every level above it is a full git worktree of that clone \
    (`git worktree add`), its parent set with `git config branch.<branch>.ccvcslibParent` and the clone's \
    trunk with `git config ccvcslib.trunk`.";
const SPARSE: &str = "Level 1 is the run's clone; every level above it is a git worktree of that clone with cone \
    sparse-checkout (`git sparse-checkout set --cone`), the pattern shape a ccwuji folder has (root files plus named \
    folders; each level's git config and patterns are in its Sparse layout table), its parent set with \
    `git config branch.<branch>.ccvcslibParent` and the clone's trunk with `git config ccvcslib.trunk`. Ting reads \
    the sparse set through ccvcslib from `<git dir>/info/sparse-checkout`.";
const GIVEN: &str = "Each level is a folder made by ccwuji outside the run; level 1 is the trunk. The run made no \
    clone, set no git config and changed no sparse set: each level's branch, `ccvcslibParent`, git config, patterns \
    and inheritance are read from the folders. Level 1 answers the read-only cases against a cone view of its own \
    sparse set, and every level above it against a full-tree expected view at its HEAD; level k then answers the \
    outside-cone case.";
const COMPARED: &str = "Levels 1 to k-1 each answer the read-only cases against an expected view built at that \
    level's HEAD and scope, and level k answers every case.";

pub fn render_lineage_report(layout: &str, runs: &[LineageRun], verdicts: &[RuleVerdict]) -> String {
    let (mode, made) = match layout {
        "plain" => ("plain Git", format!("{PLAIN} {COMPARED}")),
        "sparse" => ("Git sparse (cone)", format!("{SPARSE} {COMPARED}")),
        "given" => ("Wuji given folders", GIVEN.into()),
        other => (other, COMPARED.into()),
    };
    let mut text = format!("# Lineage depth record: {mode}\n\n{made}\n");
    let (mut shapes, mut run_verdicts) = (Vec::new(), Vec::new());
    for run in runs.iter().filter(|run| run.fact("layout") == layout) {
        let prefix = format!("{}/", run.name);
        let own: Vec<RuleVerdict> = verdicts.iter().filter(|v| v.answer.starts_with(&prefix)).cloned().collect();
        let verdict = run_verdict(&own);
        text.push_str(&run_section(run, &own));
        text.push_str(&level_tool_table(run, &own));
        text.push_str(&sparse_layout(run));
        text.push_str(&format!("\n```text\n{}```\n\nRun verdict: {verdict}\n", render_verdicts(16, &own)));
        shapes.push((run.fact("corpus"), run.fact("shape")));
        run_verdicts.push(verdict);
    }
    text.push_str(&format!("\n## Verdict\n\n{}\n", mode_verdict(layout, &shapes, &run_verdicts)));
    text
}

fn run_section(run: &LineageRun, own: &[RuleVerdict]) -> String {
    let sampled = run.facts.iter().any(|(key, _)| key.starts_with("rss_peak_kb_level_"));
    let (rss_head, rss_rule) = if sampled { (" peak RSS |", "---|") } else { ("", "") };
    let mut text = format!(
        "\n## {}\n\nrun {} · corpus {} · shape {} · trunk {}\n\n\
         | level | branch | parent link | depth | first call | compare |{rss_head}\n|---|---|---|---|---|---|{rss_rule}\n",
        run.name,
        run.fact("run_id"),
        run.fact("corpus"),
        run.fact("shape"),
        run.fact("trunk"),
    );
    let branches: Vec<&str> = run.fact("branches").split_whitespace().collect();
    let refused = run.fact("depth_read") == "refused";
    for n in 1..=run.fact("shape_levels").parse::<usize>().unwrap_or(0) {
        let branch = branches.get(n - 1).copied().unwrap_or("not read");
        let parent = match (n, run.fact(&format!("parent_level_{n}"))) {
            (1, _) => "-",
            (_, "") => "not read",
            (_, got) => got,
        };
        let depth = match run.fact(&format!("depth_level_{n}")) {
            "" if n > 8 && refused => "refused".to_owned(),
            "" => "not read".to_owned(),
            got => format!("{got} (shape {n})"),
        };
        let depth = match run.fact(&format!("not_read_in_time_level_{n}")) {
            "" => depth,
            late => format!("{depth}; notReadInTime {late}"),
        };
        let (first_call, compare) = (first_call_cell(run, n), compare_cell(run, own, n));
        let peak = peak_rss_cell(run, n, sampled);
        text.push_str(&format!("| {n} | {branch} | {parent} | {depth} | {first_call} | {compare} |{peak}\n"));
    }
    let commit = run.fact("parent_moves_commit");
    if !commit.is_empty() {
        let child = run.fact("parent_moves_child").rsplit('/').next().unwrap_or_default();
        let branch = run.fact("parent_moves_branch");
        text.push_str(&format!("\nParent moves: {commit} on {branch}; level k {child} asked after it.\n"));
    }
    text
}

fn peak_rss_cell(run: &LineageRun, n: usize, sampled: bool) -> String {
    if !sampled {
        return String::new();
    }
    match run.fact(&format!("rss_peak_kb_level_{n}")).parse::<u64>() {
        Ok(kb) => format!(" {} MB |", (kb + 512) / 1024),
        Err(_) => " not sampled |".into(),
    }
}

fn first_call_cell(run: &LineageRun, n: usize) -> String {
    if n == 1 || n > 8 {
        return "-".into();
    }
    let k = n - 1;
    let exit = run.fact(&format!("first_call_exit_{k}"));
    if exit.is_empty() {
        return "not recorded".into();
    }
    let builder = if run.fact(&format!("builder_line_{k}")).is_empty() { "no builder line" } else { "builder line" };
    let status = match run.fact(&format!("status_building_{k}")) {
        "taken exit 75" => "status while building".to_string(),
        value if value.starts_with("taken exit ") => format!("status exit {}, want 75", &value["taken exit ".len()..]),
        "not taken: no building answer before ready" => "no building answer before ready".to_string(),
        value if value.starts_with("not taken") => "no building status (build done first)".to_string(),
        _ => "no building status".to_string(),
    };
    let ready = if run.fact(&format!("ready_exit_{k}")) == "0" { "ready" } else { "not ready" };
    format!("exit {exit}; {builder}; {status}; {ready}")
}

fn run_verdict(verdicts: &[RuleVerdict]) -> &'static str {
    if verdicts.iter().any(|v| matches!(v.outcome, Fail(_))) {
        return "FAIL";
    }
    if verdicts.iter().any(|v| matches!(&v.outcome, NotRun(why) if why.starts_with("NOT READY"))) {
        return "NOT READY";
    }
    if verdicts.is_empty() || verdicts.iter().any(|v| matches!(v.outcome, NotRun(_))) {
        return "NOT RUN";
    }
    "PASS"
}

fn mode_verdict(layout: &str, shapes: &[(&str, &str)], run_verdicts: &[&str]) -> String {
    if let Some(worst) = ["FAIL", "NOT READY"].into_iter().find(|v| run_verdicts.contains(v)) {
        return worst.into();
    }
    if shapes.is_empty() {
        return format!("INCOMPLETE: no {layout} run");
    }
    let missing = if layout == "given" { Vec::new() } else { missing_shapes(layout, shapes) };
    if !missing.is_empty() {
        return format!("INCOMPLETE: not run in this run: {}", missing.join(", "));
    }
    if run_verdicts.contains(&"NOT RUN") {
        return "NOT RUN".into();
    }
    "PASS".into()
}

fn missing_shapes(layout: &str, shapes: &[(&str, &str)]) -> Vec<String> {
    let mut corpora: Vec<&str> = Vec::new();
    if shapes.iter().any(|&(corpus, _)| corpus != "moot" && corpus != "ting") {
        corpora.extend(["moot", "ting"]);
    }
    for &(corpus, _) in shapes {
        if !corpora.contains(&corpus) {
            corpora.push(corpus);
        }
    }
    corpora
        .into_iter()
        .flat_map(|corpus| ["4", "8", "9"].map(|n| (corpus, format!("{layout}-{n}"))))
        .filter(|(corpus, shape)| !shapes.iter().any(|&(c, s)| c == *corpus && s == shape.as_str()))
        .map(|(corpus, shape)| format!("{corpus}-{shape}"))
        .collect()
}
