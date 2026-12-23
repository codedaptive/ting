use std::sync::LazyLock;

use ::regex::Regex;

use super::{python_annotation_evidence, PythonEvidence};

static SELF_TYPE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:typing(?:_extensions)?\.)?Self$").ok());

pub(crate) fn python_is_self_annotation(annotation: &str) -> bool {
    matches!(
        python_annotation_evidence(annotation),
        Some(PythonEvidence::Type { name, .. }) if SELF_TYPE.as_ref().is_some_and(|re| re.is_match(&name))
    )
}
