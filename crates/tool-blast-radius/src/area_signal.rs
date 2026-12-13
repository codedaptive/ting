//! `area_signal`: one area of changed files, with its hub label and test signal.

use super::{hub_label, Area, AreaTests};
use shared::locale_compare;
use std::collections::{BTreeSet, HashMap, HashSet};
use tool_support::queries_shared::BlastNode;

/// A seed's name and how it ranks as the area's hub.
struct Candidate<'a> {
    name: &'a str,
    behavioural: bool,
    degree: u32,
}

/// The area keyed by `dir` holding `files` (path, walk seeds), as the fork's `changedAreas` fills and finishes
/// it (blast.ts:456-505). `in_degree` and `test_sources` are the store's per-seed counts, `test_sources` holding
/// only test-file paths and only for seeds some test reaches; `changed_tests` are the test files the diff
/// changed.
///
/// Reach is measured over behaviour only (functions, methods, classes and components): nothing calls a type, so
/// counting interfaces would report a fully tested area as partly unreached. The hub, which labels the area, is
/// the most-depended-on behavioural seed, a type only when the area has none. The signal is `Na` with no
/// behavioural seed, else `Changed` when a test file reaching it is in the diff, `Stale` when one reaches it but is
/// not, `Untested` when none does.
pub(crate) fn area_signal(
    dir: String,
    files: &[(&str, &[BlastNode])],
    in_degree: &HashMap<String, u32>,
    test_sources: &HashMap<String, BTreeSet<String>>,
    changed_tests: &HashSet<&str>,
) -> Area {
    let mut test_files = BTreeSet::new();
    let mut candidates = Vec::new();
    let (mut seeds, mut reached, mut behavioural) = (0, 0, 0);
    let mut unreached = Vec::new();
    for node in files.iter().flat_map(|(_, nodes)| nodes.iter()) {
        seeds += 1;
        let is_behaviour = matches!(
            node.kind.as_str(),
            "function" | "method" | "class" | "component"
        );
        let from = test_sources.get(&node.id);
        test_files.extend(from.into_iter().flatten().cloned());
        candidates.push(Candidate {
            name: &node.name,
            behavioural: is_behaviour,
            degree: in_degree.get(&node.id).copied().unwrap_or(0),
        });
        if !is_behaviour {
            continue;
        }
        behavioural += 1;
        match from {
            Some(_) => reached += 1,
            None => unreached.push(node.name.clone()),
        }
    }
    candidates.sort_by(|a, b| {
        b.behavioural
            .cmp(&a.behavioural)
            .then(b.degree.cmp(&a.degree))
            .then_with(|| locale_compare(a.name, b.name))
    });
    let seed_names: Vec<String> = candidates.iter().map(|c| c.name.to_string()).collect();
    let changed_test_files: Vec<String> = test_files
        .iter()
        .filter(|t| changed_tests.contains(t.as_str()))
        .cloned()
        .collect();
    let tests = match (
        behavioural,
        changed_test_files.is_empty(),
        test_files.is_empty(),
    ) {
        (0, _, _) => AreaTests::Na,
        (_, false, _) => AreaTests::Changed,
        (_, true, false) => AreaTests::Stale,
        (_, true, true) => AreaTests::Untested,
    };
    let mut paths: Vec<String> = files.iter().map(|(p, _)| p.to_string()).collect();
    paths.sort();
    Area {
        label: hub_label(&seed_names, &dir),
        key: dir,
        files: paths,
        seeds,
        tests,
        test_files: test_files.into_iter().collect(),
        changed_test_files,
        reached,
        behavioural,
        unreached,
        seed_names,
    }
}
