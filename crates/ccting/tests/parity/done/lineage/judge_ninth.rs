use super::super::RuleOutcome::{Fail, Pass};
use super::super::{RuleOutcome, RuleVerdict};

use super::{listing_change, ninth_job_lines, LineageRun, CEILING_OWNER};

pub fn judge_ninth(run: &LineageRun) -> Vec<RuleVerdict> {
    let broke = run.facts.iter().any(|(key, _)| key == "broke");
    let over_ceiling = run.fact("shape_levels").parse::<usize>().is_ok_and(|n| n > 8);
    if !over_ceiling || (broke && run.fact("depth_read") != "refused") {
        return Vec::new();
    }
    [("listing", listing(run)), ("builder-log", builder_log(run)), ("depth", depth(run))]
        .into_iter()
        .map(|(row, outcome)| RuleVerdict {
            rule: 81,
            answer: format!("{}/ninth/{row}", run.name),
            line: None,
            outcome,
            owner: CEILING_OWNER.into(),
        })
        .collect()
}

fn file<'a>(run: &'a LineageRun, name: &str) -> Option<&'a str> {
    run.ninth.iter().find(|(key, _)| key == name).map(|(_, text)| text.as_str())
}

fn listing(run: &LineageRun) -> RuleOutcome {
    match (file(run, "before.tsv"), file(run, "after.tsv")) {
        (Some(before), Some(after)) => listing_change(before, after).map_or_else(Fail, |()| Pass),
        (None, _) => Fail("no before.tsv".into()),
        (_, None) => Fail("no after.tsv".into()),
    }
}

fn builder_log(run: &LineageRun) -> RuleOutcome {
    let root = run.fact("ting_root");
    match file(run, "builder.log") {
        None => Fail("no builder.log copy".into()),
        Some(_) if root.is_empty() => Fail("missing ting_root".into()),
        Some(log) => ninth_job_lines(log, root)
            .first()
            .map_or(Pass, |line| Fail(format!("builder.log has a job line for the ninth level: {line}"))),
    }
}

fn depth(run: &LineageRun) -> RuleOutcome {
    let read = run.fact("depth_read");
    if read == "refused" && !run.facts.iter().any(|(key, _)| key == "depth_level_9") {
        return Pass;
    }
    Fail(format!("ninth level claims a depth read: depth_read {read}"))
}
