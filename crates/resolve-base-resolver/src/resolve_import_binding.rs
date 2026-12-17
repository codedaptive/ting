//! `JsImportResolver::resolve_import_binding`: what one import of the file gives a reference.

use std::collections::HashSet;

use resolve_base_exports::ExportWant;
use resolve_base_exports::is_stated_default_export;
use super::js_import_resolver::JsImportResolver;
use resolve_base_exports::resolve_static_member;
use super::resolve_via_import::CONFIDENCE;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths_import::is_esm_language;
use resolve_base_objects::resolve_object_literal_member;
use resolve_base_model::types::ImportMapping;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::Node;

impl JsImportResolver {
    /// What `imp` gives `r` when it binds `r`'s name or the receiver of `Name.member`: the export the import names,
    /// through re-export chains; `None` when it binds neither, or binds no answer (import-resolver.ts:3404-3510 at
    /// 4fdda779). A member read through a non-namespace binding goes on:
    /// - Through a default binding (ES-module family only), the member is first looked up as what the module exports
    ///   under that name, `require('./m')` being the whole module. Where the default found is only the guess at the
    ///   module's first export (not `is_stated_default_export`), that export wins, even where no default is found
    ///   at all (:3433-3438).
    /// - Otherwise the member of a named class import (`Foo.bar()`) resolves to the member; else, where the binding
    ///   is a constant or variable holding an object literal (`d.f()` after `import { d }`), the literal's member found
    ///   by containment (:3458-3469); else the module's export of that name (`module.exports = main;
    ///   module.exports.extra = ...`, :3488); else, under a guessed default, nothing, since the receiver is unknown
    ///   (:3499); else the binding's own target.
    ///
    /// The fork's steps for a member whose property aliases another binding (:3470-3471) and for an imported instance
    /// (:3474-3485) are not taken here: such a member read goes on to the module's export of that name
    /// (`member_target`).
    pub(super) fn resolve_import_binding(
        &self,
        imp: &ImportMapping,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        let member = r
            .reference_name
            .strip_prefix(imp.local_name.as_str())
            .and_then(|rest| rest.strip_prefix('.'));
        if imp.local_name != r.reference_name && member.is_none() {
            return None;
        }
        let path = self.resolve_path(ctx, &imp.source, &r.file_path, r.language)?;
        let want = export_want(imp, r);
        let find = |want: &ExportWant| {
            self.find_exported_symbol(ctx, &path, want, r.language, &mut HashSet::new(), 0)
        };
        let target = find(&want);
        let member_read = member.filter(|_| !imp.is_namespace);
        let through_default = member_read.filter(|_| imp.is_default && is_esm_language(r.language));
        let exported = through_default.and_then(|member| {
            find(&ExportWant {
                is_default: false,
                is_namespace: true,
                member_name: Some(member.to_string()),
                ..want.clone()
            })
        });
        let guessed = through_default.is_some()
            && !target
                .as_ref()
                .is_some_and(|t| is_stated_default_export(t, ctx));
        if let (true, Some(exported)) = (guessed, &exported) {
            return Some(link(r, exported));
        }
        let target = target?;
        match member_read {
            Some(member) => member_target(&target, r, &imp.local_name, member, exported, guessed, ctx),
            None => Some(link(r, &target)),
        }
    }
}

/// `r` linked to `node` by its import.
fn link(r: &UnresolvedRef, node: &Node) -> ResolvedRef {
    ResolvedRef::new(r, &node.id, CONFIDENCE, ResolvedBy::Import)
}

/// The export `imp` names, as `find_exported_symbol` looks for it (:3419-3423).
fn export_want(imp: &ImportMapping, r: &UnresolvedRef) -> ExportWant {
    ExportWant {
        is_default: imp.is_default,
        is_namespace: imp.is_namespace,
        exported_name: if imp.is_default {
            "default".to_string()
        } else {
            imp.exported_name.clone()
        },
        // The fork's `ref.referenceName.replace(imp.localName + '.', '')` (:3420-3422): the name itself when it
        // reads no member.
        member_name: imp
            .is_namespace
            .then(|| r.reference_name.replacen(&format!("{}.", imp.local_name), "", 1)),
    }
}

/// What `r`, reading `member` (the text after `local_name.`) through the non-namespace binding `local_name`, links to
/// once the binding's `target` is found: the member of a named class import, else the first name of `member` in the
/// object literal a constant or variable `target` holds, else the module's `exported` member, else nothing under a
/// `guessed` default, else `target` itself (:3448-3505).
fn member_target(
    target: &Node,
    r: &UnresolvedRef,
    local_name: &str,
    member: &str,
    exported: Option<Node>,
    guessed: bool,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    // `Foo.bar()` on a NAMED class import: `Foo` resolved to the class; descend to the member, or the call would link
    // to the class and be promoted to an `instantiates` edge.
    resolve_static_member(target, r, local_name, ctx)
        .map(|found| link(r, &found))
        .or_else(|| {
            let head = member.split('.').next().filter(|head| !head.is_empty())?;
            resolve_object_literal_member(target, head, r, ctx, CONFIDENCE, ResolvedBy::Import)
        })
        .or_else(|| exported.map(|exported| link(r, &exported)))
        .or_else(|| (!guessed).then(|| link(r, target)))
}
