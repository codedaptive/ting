//! `match_vb_member_read`: a VB.NET member read resolved to the member its receiver's type declares or inherits.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{AlsoTarget, ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{EdgeKind, Node, NodeKind};

use resolve_vbnet_binding::{is_vb_shared_member, vb_names_without_running};
use resolve_vbnet_lookup::{vb_module_member_in, vb_types_in_namespace};
use resolve_vbnet_receiver::{VB_INSTANCE_READ_KINDS, VbReceiver, vb_head_member_of, vb_member_on, vb_path_receiver, vb_runnable_overload, vb_unescaped};
use crate::read_through::read_through;
use crate::vb_member_path::{VbMemberPath, vb_member_path};

mod kinds;
use kinds::{VB_READ_KINDS};

/// Resolves a VB.NET member read or write to the member the receiver path's type declares or inherits (fork
/// `matchVbMemberRead`, vbnet-receivers.ts:1706-1804). Through a namespace: the type, or the Module's member, it
/// declares by that name. Through a value: the member of the value's type at 0.9 by instance method. Through a type's
/// name: a `Shared` member before a same-named instance one, never the member the read is in; a value named like its
/// type ("Color Color") reads an instance member as a value does; a method at 0.85 by qualified name; else the member
/// at 0.9 by qualified name, with the type as a second target (`read_through`) when the type is named itself. A method
/// named without `AddressOf` or `NameOf` runs: its overload that takes no arguments, as a `calls` edge. A bare head
/// name that is a field, property or Module variable is read too (`vb_head_member_of`): beside the member, unless that
/// is run, or alone where nothing is read through it. `None` when the name is no member path, or a link of the path
/// is not typed here (an outside type, `Object`, or a name meaning two project types).
pub fn match_vb_member_read(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let path = vb_member_path(&r.reference_name)?;
    let at = vb_path_receiver(&path.head, &path.links, r, ctx);
    let read = Read { name: vb_unescaped(&path.member), path: &path, r, ctx };
    match at {
        Some(VbReceiver { namespace: Some(ns), .. }) => read.through_namespace(&ns),
        Some(at) if !at.owners.is_empty() && !at.through_type => read.with_head(read.through_value(&at)),
        Some(at) if !at.owners.is_empty() => read.through_type(&at),
        _ => read.with_head(None),
    }
}

/// One member read: the member's name (unescaped), its path and reference.
struct Read<'a> {
    name: &'a str,
    path: &'a VbMemberPath,
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
}

impl Read<'_> {
    /// Whether the read runs `member`: a method not named by `AddressOf` or `NameOf`.
    fn calls(&self, member: &Node) -> bool {
        member.kind == NodeKind::Method && !vb_names_without_running(self.r, self.ctx)
    }

    /// The node the read reaches for `member`: the overload that runs, when it runs.
    fn run(&self, member: Node) -> Option<Node> {
        if self.calls(&member) {
            return vb_runnable_overload(&member, self.r, self.ctx);
        }
        Some(member)
    }

    /// `member` at `confidence` by `by`, as a `calls` edge when the read runs it.
    fn answer(&self, member: &Node, confidence: f64, by: ResolvedBy) -> ResolvedRef {
        let mut read = ResolvedRef::new(self.r, &member.id, confidence, by);
        if self.calls(member) {
            read.edge_kind = Some(EdgeKind::Calls);
        }
        read
    }

    /// The member found on `at`'s owners by the name, else by `[name]`.
    fn member_on(&self, at: &VbReceiver, typed: bool, fits: &dyn Fn(&Node) -> bool) -> Option<Node> {
        let typed = if typed { at.typed.as_ref() } else { None };
        let bracketed = format!("[{}]", self.name);
        vb_member_on(&at.owners, self.name, self.r, self.ctx, true, typed, Some(fits))
            .or_else(|| vb_member_on(&at.owners, &bracketed, self.r, self.ctx, true, typed, Some(fits)))
            .map(|found| found.node)
    }

    /// The member a bare head name reads, beside `read`: alone when nothing is read, not added to a run.
    fn with_head(&self, read: Option<ResolvedRef>) -> Option<ResolvedRef> {
        let head = if self.path.links.is_empty() { vb_head_member_of(&self.path.head, self.r, self.ctx) } else { None };
        let Some(head) = head else {
            return read;
        };
        let Some(mut read) = read else {
            return Some(ResolvedRef::new(self.r, &head.id, 0.9, ResolvedBy::InstanceMethod));
        };
        if read.edge_kind != Some(EdgeKind::Calls) {
            read.also_targets.push(AlsoTarget { target_node_id: head.id, metadata: None });
        }
        Some(read)
    }

    /// A type, or a Module's member, read through namespace `ns`.
    fn through_namespace(&self, ns: &[String]) -> Option<ResolvedRef> {
        let target = match vb_types_in_namespace(ns, self.name, self.r, self.ctx) {
            Some(types) if !types.is_empty() => types.into_iter().next(),
            Some(_) => vb_module_member_in(ns, self.name, self.r, self.ctx).and_then(|m| self.run(m)),
            None => None,
        }
        .filter(|t| t.id != self.r.from_node_id)?;
        let confidence = if target.kind == NodeKind::Method { 0.85 } else { 0.9 };
        Some(self.answer(&target, confidence, ResolvedBy::QualifiedName))
    }

    /// The nearest member the value's type declares or inherits; `None` when that is the member the read is in.
    fn through_value(&self, at: &VbReceiver) -> Option<ResolvedRef> {
        let fits = |n: &Node| VB_INSTANCE_READ_KINDS.contains(&n.kind);
        let member = self.member_on(at, true, &fits).and_then(|m| self.run(m))?;
        (member.id != self.r.from_node_id).then(|| self.answer(&member, 0.9, ResolvedBy::InstanceMethod))
    }

    /// A member read through a type's name.
    fn through_type(&self, at: &VbReceiver) -> Option<ResolvedRef> {
        // Not the member the read is written in: staxrip's `Overrides ReadOnly Property Package` returns the class's
        // `Shared ReadOnly Property Package`.
        let fits = |n: &Node| VB_READ_KINDS.contains(&n.kind) && n.id != self.r.from_node_id;
        let mut member = self.member_on(at, false, &fits)?;
        // Of a `Shared` member and an instance one of the same name, a type's name reads the `Shared` one.
        if member.is_static != Some(true) {
            let shared = self.ctx.get_nodes_by_qualified_name(&member.qualified_name).into_iter().find(|n| {
                n.is_static == Some(true) && n.file_path == member.file_path && fits(n)
            });
            member = shared.unwrap_or(member);
        }
        let member = self.run(member.clone()).unwrap_or(member);
        if at.color_color && !is_vb_shared_member(&member, self.ctx) {
            return self.with_head(Some(self.answer(&member, 0.9, ResolvedBy::InstanceMethod)));
        }
        if member.kind == NodeKind::Method {
            return Some(self.answer(&member, 0.85, ResolvedBy::QualifiedName));
        }
        // A type named through another (`Outer.Mode.Fast`) is linked by the read that names it (`Outer.Mode`), so
        // only a type named itself is linked here.
        if self.path.links.is_empty() {
            return read_through(&member, &at.owners, self.r, self.ctx, 0.9);
        }
        Some(ResolvedRef::new(self.r, &member.id, 0.9, ResolvedBy::QualifiedName))
    }
}
