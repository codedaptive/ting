//! A Python call through one attribute of a known class.

use std::collections::BTreeSet;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use shared_model::Node;

use crate::python_attr_class::python_attr_class;
use resolve_python_classes::{python_hierarchy_known, python_method_on_class};
use resolve_python_methods::{PythonAttrAnswer, PythonTypeAnswer, python_subclass_method};

/// `r`'s answer for a call of `method` through `owner.attr` (fork `pythonAttrCallOn`, name-matcher.ts:28846-28876,
/// without its memo). The attribute's type (`python_attr_class`) decides: a built-in or outside type is no edge
/// (`Some(None)`); an unknown type or an attribute no class body mentions leaves the call open (`None`); a project
/// class gives its own or inherited method (`python_method_on_class`), else the one subclass that defines it
/// (`python_subclass_method`), else no edge when every base in its hierarchy is known (`python_hierarchy_known`)
/// and the call open when a base the reader cannot find might hold the method. The files read are added to `read`.
pub(crate) fn python_attr_call_on(
    owner: &Node,
    attr: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    read: &mut BTreeSet<String>,
) -> Option<Option<ResolvedRef>> {
    let cls = match python_attr_class(owner, attr, ctx, read) {
        PythonAttrAnswer::Typed(PythonTypeAnswer::Runtime) => return Some(None),
        PythonAttrAnswer::Typed(PythonTypeAnswer::Class(cls)) => cls,
        PythonAttrAnswer::Typed(PythonTypeAnswer::Unknown) | PythonAttrAnswer::Absent => return None,
    };
    if let Some(hit) = python_method_on_class(&cls, method, r, ctx, read).or_else(|| python_subclass_method(&cls, method, r, ctx)) {
        return Some(Some(hit));
    }
    python_hierarchy_known(&cls, ctx).then_some(None)
}
