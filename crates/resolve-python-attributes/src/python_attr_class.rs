//! The type a Python class attribute holds, read through the class's bases.

use std::collections::{BTreeSet, HashSet};

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use resolve_python_methods::{PythonAttrAnswer, PythonTypeAnswer, python_agree};
use crate::python_attr_statements::python_attr_statements;
use resolve_python_classes::python_class_bases;
use crate::python_evidence_class::python_evidence_class;
use crate::python_has_outside_base::python_has_outside_base;
use crate::python_evidence::PythonEvidence;

/// The classes one walk visits at most: a deeper or cyclic hierarchy is cut there.
const MAX_CLASSES: usize = 5;

/// What `owner.attr` holds (fork `pythonAttrClass` and `pythonAttrClassWalk`, name-matcher.ts:28692-28709 and
/// :28711-28749, without the memo). When the owner's own body mentions the attribute (`python_attr_statements`),
/// it decides: each piece of evidence comes to a class (`python_evidence_class`), a factory that comes to nothing
/// is dropped, and the rest must be one answer (`Unknown` when none is left or they differ). Otherwise each base
/// its `class` line names in the project is walked, and those that do not answer `Absent` must agree
/// (`python_agree`). With none, a base from outside the project (`python_has_outside_base`) supplies the attribute
/// (`Runtime`); else `Absent`. At most five classes are visited, each once; a class past that is `Absent`. Every
/// class visited adds its file to `read`.
pub(crate) fn python_attr_class(
    owner: &Node,
    attr: &str,
    ctx: &dyn ResolutionContext,
    read: &mut BTreeSet<String>,
) -> PythonAttrAnswer {
    walk(owner, attr, ctx, read, &mut HashSet::new())
}

fn walk(
    owner: &Node,
    attr: &str,
    ctx: &dyn ResolutionContext,
    read: &mut BTreeSet<String>,
    seen: &mut HashSet<String>,
) -> PythonAttrAnswer {
    if seen.contains(&owner.id) || seen.len() >= MAX_CLASSES {
        return PythonAttrAnswer::Absent;
    }
    seen.insert(owner.id.clone());
    read.insert(owner.file_path.clone());
    let (mentioned, evidence) = python_attr_statements(owner, attr, ctx);
    if mentioned {
        return PythonAttrAnswer::Typed(own_answer(&evidence, owner, ctx, read));
    }
    let mut from_bases = Vec::new();
    for base in python_class_bases(owner, ctx).iter().flatten() {
        if let PythonAttrAnswer::Typed(got) = walk(base, attr, ctx, read, seen) {
            from_bases.push(got);
        }
    }
    if !from_bases.is_empty() {
        return PythonAttrAnswer::Typed(python_agree(&from_bases));
    }
    // No project class in the hierarchy assigns it: a base from outside (Django's `TestCase` or `View`) is where it
    // comes from (`self.client`, `self.request`), and none of its methods is the project's.
    if python_has_outside_base(owner, ctx) {
        PythonAttrAnswer::Typed(PythonTypeAnswer::Runtime)
    } else {
        PythonAttrAnswer::Absent
    }
}

/// The one answer the owner's own typed statements agree on; a factory whose result cannot be read is untyped.
fn own_answer(
    evidence: &[PythonEvidence],
    owner: &Node,
    ctx: &dyn ResolutionContext,
    read: &mut BTreeSet<String>,
) -> PythonTypeAnswer {
    let mut answers = Vec::new();
    for ev in evidence {
        let made = python_evidence_class(ev, &owner.file_path, ctx, read, 0, None);
        if made != PythonTypeAnswer::Unknown || !matches!(ev, PythonEvidence::Factory { .. }) {
            answers.push(made);
        }
    }
    let key = |a: &PythonTypeAnswer| match a {
        PythonTypeAnswer::Class(n) => Some(Some(n.id.clone())),
        PythonTypeAnswer::Runtime => Some(None),
        PythonTypeAnswer::Unknown => None,
    };
    match answers.first() {
        Some(first) if answers.iter().all(|a| key(a) == key(first)) => first.clone(),
        _ => PythonTypeAnswer::Unknown,
    }
}
