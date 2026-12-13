//! The annotation and value one Python statement gives an attribute.

use ::regex::Regex;

/// What the statement `text` annotates and assigns the attribute, read by `pattern` (a class-level or a
/// `self.`/`cls.` pattern whose group 1 is the annotation and group 2, or 3, the value), or `None` when it matches
/// neither (fork name-matcher.ts:28307-28308, the patterns :28277-28278).
pub(crate) fn python_attr_assignment(pattern: Option<&Regex>, text: &str) -> Option<(Option<String>, Option<String>)> {
    let m = pattern?.captures(text)?;
    let annotation = m.get(1).map(|g| g.as_str().to_string());
    let value = m.get(2).or_else(|| m.get(3)).map(|g| g.as_str().to_string());
    (annotation.is_some() || value.is_some()).then_some((annotation, value))
}
