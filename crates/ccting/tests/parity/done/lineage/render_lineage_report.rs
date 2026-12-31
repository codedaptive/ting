use super::super::{render_verdicts, RuleVerdict};

use super::{
    compare_cell, fresh_worktree_line, level_tool_table, mode_verdict, run_verdict, sparse_layout, LineageRun,
};

const PLAIN: &str = "Level 1 is the run's clone; every level above it is a full git worktree of that clone \
    (`git worktree add`), its parent set with `git config branch.<branch>.ccvcslibParent` and the clone's \
    trunk with `git config ccvcslib.trunk`.";
const SPARSE: &str = "Level 1 is the run's clone; every level above it is a git worktree of that clone with cone \
    sparse-checkout (`git sparse-checkout set --cone`), the pattern shape a ccwuji folder has (root files plus named \
    folders; each level's git config and patterns are in its Sparse layout table), its parent set with \
    `git config branch.<branch>.ccvcslibParent` and the clone's trunk with `git config ccvcslib.trunk`. Ting reads \
    the sparse set through ccvcslib from `<git dir>/info/sparse-checkout`.";
const GIVEN: &str = "Each level is a folder made by ccwuji outside the run; level 1 is the trunk. The run made none \
    of these folders and changed no level's git config or sparse set: each level's branch, `ccvcslibParent`, git \
    config, patterns and inheritance are read from the folders. It cut a fresh worktree from level k in the given \
    clone: branch `lineage-fresh`, with its own sparse set, one commit and \
    `git config branch.lineage-fresh.ccvcslibParent`, all removed after its answers. Its cases leave commits in \
    the folders: the outside-cone commit on level k, and from 4 levels the parent-moves commit on level k-1. \
    Each level answers the read-only cases against a view at its HEAD. Level 1 uses its own cone sparse set when \
    it has one and the full tree otherwise (`sparse_reference` records which). Every higher level uses the full \
    tree. Level k then answers the outside-cone case.";
const COMPARED: &str = "Levels 1 to k-1 each answer the read-only cases, and level k answers every case. \
    The expected view for each level is a full checkout at that level's HEAD.";
const CONE: &str = "Only `PARITY_SPARSE_REFERENCE=cone` changes the expected view for sparse levels \
    to a cone sparse checkout.";

pub fn render_lineage_report(layout: &str, runs: &[LineageRun], verdicts: &[RuleVerdict]) -> String {
    let (mode, made) = match layout {
        "plain" => ("plain Git", format!("{PLAIN} {COMPARED}")),
        "sparse" => ("Git sparse (cone)", format!("{SPARSE} {COMPARED} {CONE}")),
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
    text.push_str(&fresh_worktree_line(run));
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
