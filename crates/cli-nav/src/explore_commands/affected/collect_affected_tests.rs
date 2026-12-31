//! `collect_affected_tests`: the breadth-first walk from changed files to the test files that depend on them
//! (`codegraph.ts:3084-3116` at `4fdda779`), with which tests it reached only through uncertain edges and whether
//! the depth cut it short (SPEC-ting-server rules 46 and 49).

use super::affected_walk::AffectedWalk;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

/// A file's dependents, each with whether the step from it is certain.
type Steps = Vec<(String, bool)>;

/// What one walk from one changed file reached.
struct Reach {
    tests: BTreeSet<String>,
    visited: HashSet<String>,
    cut_short: bool,
}

/// The walk from `changed` through `dependents`, which gives each file's dependents as `(path, certain)`.
///
/// `tests` and `traversed` are the fork's: a changed file `is_test` accepts is listed itself and not walked; each
/// other changed file is walked breadth-first with its own visited set, a dependent test is listed and not walked
/// further and any other dependent is queued one level deeper; a file at depth `max_depth` or more is not expanded
/// (a NaN `max_depth` never compares as reached, so the walk is unbounded); `traversed` counts the distinct
/// dependents met across the walks. `uncertain` holds the listed tests that the same walk over certain steps alone,
/// within the same depth, reaches from no changed file; a changed test is never uncertain. `cut_short` is true when
/// a file at depth `max_depth` or more has a dependent its walk has not visited. `dependents` is asked once per file.
pub(super) fn collect_affected_tests(
    changed: &[String],
    max_depth: f64,
    is_test: &dyn Fn(&str) -> bool,
    dependents: &mut dyn FnMut(&str) -> Steps,
) -> AffectedWalk {
    let mut known: HashMap<String, Steps> = HashMap::new();
    let mut step = |file: &str| known.entry(file.to_string()).or_insert_with(|| dependents(file)).clone();
    let mut tests = BTreeSet::new();
    let mut certain = HashSet::new();
    let mut traversed = HashSet::new();
    let mut cut_short = false;
    for file in changed {
        if is_test(file) {
            tests.insert(file.clone());
            certain.insert(file.clone());
            continue;
        }
        let reach = walk(file, max_depth, is_test, false, &mut step);
        tests.extend(reach.tests);
        traversed.extend(reach.visited.into_iter().filter(|visited| visited != file));
        cut_short |= reach.cut_short;
        certain.extend(walk(file, max_depth, is_test, true, &mut step).tests);
    }
    let uncertain = tests.iter().filter(|test| !certain.contains(*test)).cloned().collect();
    AffectedWalk {
        tests: tests.into_iter().collect(),
        levels: Default::default(),
        traversed: traversed.len(),
        uncertain,
        cut_short,
    }
}

/// One breadth-first walk from `start` over `step`'s dependents, or over its certain ones alone when `certain_only`.
fn walk(
    start: &str,
    max_depth: f64,
    is_test: &dyn Fn(&str) -> bool,
    certain_only: bool,
    step: &mut dyn FnMut(&str) -> Steps,
) -> Reach {
    let mut reach = Reach {
        tests: BTreeSet::new(),
        visited: HashSet::from([start.to_string()]),
        cut_short: false,
    };
    let mut queue = VecDeque::from([(start.to_string(), 0u32)]);
    while let Some((current, depth)) = queue.pop_front() {
        let mut next = step(&current)
            .into_iter()
            .filter(|(_, certain)| *certain || !certain_only)
            .map(|(path, _)| path);
        if f64::from(depth) >= max_depth {
            reach.cut_short |= next.any(|dependent| !reach.visited.contains(&dependent));
            continue;
        }
        for dependent in next {
            if !reach.visited.insert(dependent.clone()) {
                continue;
            }
            if is_test(&dependent) {
                reach.tests.insert(dependent);
            } else {
                queue.push_back((dependent, depth + 1));
            }
        }
    }
    reach
}
