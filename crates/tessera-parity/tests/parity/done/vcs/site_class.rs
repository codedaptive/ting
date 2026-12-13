//! One row of site_classes.tsv: a production site classed as a name test on a path.

/// A classified source site, matched by path and a needle in the line's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteClass {
    /// The repo-relative path of the file.
    pub path: String,
    /// Text the site's line holds.
    pub needle: String,
    /// The class: `name-filter`.
    pub class: String,
    /// Why the site is in its class, read from the code.
    pub why: String,
}
