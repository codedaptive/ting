//! Judges the source sites for Done 9 (a): no production code asks version control outside ccvcslib.
use super::{judge_production_site, lane_note, owning_lane, site_scope, ProductionVerdict, Scope, Site, SiteClass, SiteJudgement};
use crate::done::Assertion;

/// The rules behind the report lines judge_production_site does not word (under server spec rule 19); each report
/// line carries its rule's text.
const NAME_FILTER: &str = "a name test on a path: reads no version-control file or state";
const TEST: &str = "test code: listed apart, not judged (server spec rule 19 exempts the test helpers that build real repos)";
const BUILD: &str = "build script: not production code, not judged";

/// Assertion 9a over `sites`, with `classes` (site_classes.tsv) naming the production sites that are name tests.
/// Production sites only are judged, each by judge_production_site: a NameFilter goes to name_filters; a Failure is a
/// failure line, `path:line [owner] <reason>: text`, to which lane_note's note, when it has one, adds ` (<note>)`.
/// Test and build sites are listed, not judged; a class row matching no site is listed as stale, not a failure (a
/// moved site shows up as a failure anyway). 9a passes with no failure; its evidence is the failure count and the
/// failure lines joined by "; ", its owner the failures' distinct owners joined ", ", its site the first failure's.
pub fn judge_sites(sites: &[Site], classes: &[SiteClass]) -> SiteJudgement {
    let mut judgement = SiteJudgement {
        assertion: Assertion { id: "9a".into(), pass: true, evidence: String::new(), owner: String::new(), site: String::new() },
        name_filters: Vec::new(),
        tests: Vec::new(),
        builds: Vec::new(),
        stale: Vec::new(),
    };
    let mut used = vec![false; classes.len()];
    let mut failures = Vec::new();
    let mut owners: Vec<String> = Vec::new();
    let mut first_failure: Option<String> = None;
    for site in sites {
        let at = format!("{}:{}", site.path, site.line);
        let verdict = match site_scope(&site.path) {
            Scope::Test => {
                judgement.tests.push(format!("{at} {TEST}: {}", site.text));
                continue;
            }
            Scope::Build => {
                judgement.builds.push(format!("{at} {BUILD}: {}", site.text));
                continue;
            }
            Scope::Production => judge_production_site(site, classes),
        };
        match verdict {
            ProductionVerdict::NameFilter(index) => {
                used[index] = true;
                judgement.name_filters.push(format!("{at}: {} ({NAME_FILTER}; {})", site.text, classes[index].why));
            }
            ProductionVerdict::Failure { reason } => {
                let lane = lane_note(&site.path).map_or(String::new(), |note| format!(" ({note})"));
                let owner = owning_lane(&site.path);
                failures.push(format!("{at} [{owner}] {reason}: {}{lane}", site.text));
                first_failure.get_or_insert(at);
                if !owners.contains(&owner) {
                    owners.push(owner);
                }
            }
        }
    }
    judgement.stale = classes
        .iter()
        .zip(&used)
        .filter(|(_, used)| !**used)
        .map(|(class, _)| format!("{} {}", class.path, class.needle))
        .collect();
    judgement.assertion.pass = failures.is_empty();
    judgement.assertion.evidence = match failures.len() {
        0 => "0 failures".to_string(),
        n => format!("{n} failures: {}", failures.join("; ")),
    };
    judgement.assertion.owner = owners.join(", ");
    judgement.assertion.site = first_failure.unwrap_or_default();
    judgement
}
