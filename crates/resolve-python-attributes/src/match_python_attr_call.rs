//! A Python call through one attribute of a class: `self.cap.stop()`, `cls.registry.lookup()`, `cfg.client.send()`.

use std::collections::BTreeSet;

use resolve_base_model::context::ResolutionContext;
use resolve_base_python::module_scope::python_binds_locally;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use shared_model::{Node, NodeKind};

use crate::python_attr_call_on::python_attr_call_on;
use resolve_python_classes::{PythonDefKind, python_class_named};
use resolve_python_module_scope::{is_python_outside_module_receiver, python_import_keys};

/// `receiver.method` at `r` for a Python receiver with a `.` of its own (fork `matchPythonAttrCall`,
/// name-matcher.ts:28781-28822). A chain whose root is a module is the module's, never a project method: a root
/// naming a module from outside the project (`is_python_outside_module_receiver`), or one the file imports as a
/// namespace (a `python_import_keys` key ending `:*`, standing in for the fork's namespace import mappings) and no
/// function around `r` rebinds (`python_binds_locally`), gives no edge. A chain deeper than `head.attr` stays open.
/// The class owning `attr` is the innermost class of the file whose extent holds `r`'s line for `self` or `cls`; the
/// class a capitalized head names (`python_class_named`); or for any other head the class its local type names, as
/// the caller-supplied `head_type` reads it (where the fork calls `inferLocalReceiverType`, :28810-28815). No owner
/// leaves the call open; else `python_attr_call_on` answers. An edge read from files other than `r`'s carries them,
/// sorted, as `metadata.typeFrom` (a JSON array), so a sync that edits one of them can re-open it; nothing in Tessera
/// reads `typeFrom` yet. `Some(None)` decides no edge; `None` leaves the call to the caller's name guess.
pub fn match_python_attr_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    head_type: &dyn Fn(&str) -> Option<String>,
) -> Option<Option<ResolvedRef>> {
    let segs: Vec<&str> = receiver.split('.').collect();
    let root = segs[0];
    if is_python_outside_module_receiver(root, r, ctx)
        || (python_import_keys(root, &r.file_path, ctx).iter().any(|k| k.ends_with(":*"))
            && !python_binds_locally(root, r, ctx, false))
    {
        return Some(None);
    }
    let [head, attr] = segs.as_slice() else {
        return None;
    };
    let owner = attr_owner(head, r, ctx, head_type)?;
    let mut read = BTreeSet::new();
    let hit = python_attr_call_on(&owner, attr, method, r, ctx, &mut read)?;
    read.remove(&r.file_path);
    Some(hit.map(|mut found| {
        if !read.is_empty() {
            let type_from = read.into_iter().map(serde_json::Value::String).collect();
            found.metadata.get_or_insert_with(Default::default).insert("typeFrom".into(), serde_json::Value::Array(type_from));
        }
        found
    }))
}

/// The class whose `attr` the call goes through, as `head` names it at `r`.
fn attr_owner(
    head: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    head_type: &dyn Fn(&str) -> Option<String>,
) -> Option<Node> {
    if head == "self" || head == "cls" {
        return innermost_class(r, ctx);
    }
    if head.starts_with(|c: char| c.is_ascii_uppercase()) {
        return python_class_named(head, &r.file_path, ctx, PythonDefKind::Class);
    }
    python_class_named(&head_type(head)?, &r.file_path, ctx, PythonDefKind::Class)
}

/// The class of `r`'s file whose extent holds `r`'s line and starts last (fork `pythonFileClasses` and the owner
/// loop, name-matcher.ts:28827-28836 and :28802-28807, without the memo); the first of equal starts wins.
fn innermost_class(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Node> {
    ctx.get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Class && n.start_line <= r.line && n.end_line >= r.line)
        .reduce(|best, n| if n.start_line > best.start_line { n } else { best })
}
