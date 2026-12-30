//! Decides one production site of Done 9 (a): a name test on a path, or a failure and its rule.
use super::{ProductionVerdict, Site, SiteClass, SiteKind};

/// The rule for a Spawn, Git2 or Gix site (under server spec rule 19).
const SPAWN: &str = "a question to version control: a git spawn";
/// The rule for a DotGit or GitState site.
const READ: &str = "a question to version control: reads version control's files or state";

/// The verdict for production `site` against `classes` (site_classes.tsv). A row matches when it has the class, the
/// site's path, and the site's text holds its needle. A DotGit or GitState site matched by a `name-filter` row is a
/// NameFilter with the first such row's index. Every other site is a Failure: reason READ for DotGit and GitState,
/// SPAWN for the rest.
pub fn judge_production_site(site: &Site, classes: &[SiteClass]) -> ProductionVerdict {
    let matches = |c: &SiteClass, class: &str| c.class == class && c.path == site.path && site.text.contains(&c.needle);
    let reads = matches!(site.kind, SiteKind::DotGit | SiteKind::GitState);
    if let Some(index) = classes.iter().position(|c| reads && matches(c, "name-filter")) {
        return ProductionVerdict::NameFilter(index);
    }
    ProductionVerdict::Failure {
        reason: if reads { READ } else { SPAWN },
    }
}
