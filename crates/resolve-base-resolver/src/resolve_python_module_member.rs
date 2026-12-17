//! `JsImportResolver::resolve_python_module_member`: a dotted Python name whose receiver is an imported module (fork
//! `resolvePythonModuleMember`, import-resolver.ts:3698-3803 at 4fdda779).

use super::js_import_resolver::JsImportResolver;
use resolve_base_model::context::ResolutionContext;
use resolve_base_python::python_function_module_alias;
use resolve_base_model::types::ImportMapping;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;
use ::shared_model::{Node, NodeKind};
use resolve_base_python::python_import_module_path;
use ::shared_model::{EdgeKind, ReferenceKind};

impl JsImportResolver {
    /// Resolves `receiver.member…` when the receiver names a module (a file), not a symbol: `certs.where()` after
    /// `from . import certs`, `mod.func()` after `import mod` or `from pkg import mod`, `pkg.mod.func()` after
    /// `import pkg.mod`. An `import a.b as receiver` inside the calling function decides alone (:3710-3721);
    /// otherwise the first of `imports` that binds the receiver to a module file holding the member wins
    /// (:3723-3801). `None` when no module file is found, so attribute access on an imported value (`helper.attr`
    /// where `helper` is a function) is no edge here.
    pub(super) fn resolve_python_module_member(
        &self,
        r: &UnresolvedRef,
        imports: &[ImportMapping],
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        let (receiver, tail) = r.reference_name.split_once('.')?;
        let member = tail.split('.').next().unwrap_or_default();
        if receiver.is_empty() || member.is_empty() {
            return None;
        }
        let target = match python_function_module_alias(receiver, r, ctx) {
            Some(module) => {
                let path = self
                    .resolve_path(ctx, &module, &r.file_path, Language::Python)
                    .filter(|path| *path != r.file_path)?;
                self.python_bound(ctx, &path, member)?
            }
            None => imports
                .iter()
                .find_map(|imp| self.module_member_through(r, imp, receiver, ctx))?,
        };
        Some(ResolvedRef::new(r, &target.id, 0.85, ResolvedBy::Import))
    }
}

impl JsImportResolver {
    /// A call through a longer path (`utils.helpers.do_x()`, `mod.Klass.run()`, :3767-3795): descends while the next
    /// segment, spelled from the importer, is a module file; what is left must be a top-level function or class, or
    /// a class and one of its methods. Anything else is no edge, never the first segment's symbol.
    pub(super) fn call_through_modules(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        mut module_path: String,
        mut path: String,
        mut rest: &[&str],
    ) -> Option<Node> {
        while rest.len() > 1 {
            let next = format!("{module_path}.{}", rest[0]);
            let Some(sub) = self.resolve_path(ctx, &next, &r.file_path, Language::Python) else {
                break;
            };
            module_path = next;
            path = sub;
            rest = &rest[1..];
        }
        let head = self.python_bound(ctx, &path, rest[0]);
        match rest {
            [_] => head.filter(|h| matches!(h.kind, NodeKind::Function | NodeKind::Class)),
            [_, method] => {
                let class = head.filter(|h| h.kind == NodeKind::Class)?;
                let qualified = format!("{}::{method}", class.qualified_name);
                ctx.get_nodes_in_file(&class.file_path).into_iter().find(|n| {
                    n.kind == NodeKind::Method && n.name == *method && n.qualified_name == qualified
                })
            }
            _ => None,
        }
    }
}

impl JsImportResolver {
    /// The member `r` names through one mapping `imp`, when `imp` binds the receiver to a module file (:3724-3800).
    /// The module's dotted path (`python_import_module_path`) joins the source with the EXPORTED name
    /// (`from pkg import mod as alias` is `pkg.mod`, #1626); a namespace import names the module by its source. A
    /// from-import whose package binds the name itself
    /// (`python_package_binds`, :3751) names no submodule.
    pub(super) fn module_member_through(
        &self,
        r: &UnresolvedRef,
        imp: &ImportMapping,
        receiver: &str,
        ctx: &dyn ResolutionContext,
    ) -> Option<Node> {
        // `import pkg.mod` binds `pkg` under a mapping named `mod`, so the reference spells the whole path out.
        let spelled_out = imp.is_namespace
            && imp.source.contains('.')
            && imp.source.rsplit('.').next() == Some(imp.local_name.as_str())
            && r.reference_name
                .strip_prefix(imp.source.as_str())
                .is_some_and(|after| after.starts_with('.'));
        if imp.local_name != receiver && !spelled_out {
            return None;
        }
        let module_path = python_import_module_path(imp);
        let skip = if spelled_out { imp.source.len() } else { receiver.len() } + 1;
        let rest: Vec<&str> = r.reference_name[skip..].split('.').collect();
        if !imp.is_namespace && self.python_package_binds(imp, &r.file_path, ctx) {
            return None;
        }
        let path = self
            .resolve_path(ctx, &module_path, &r.file_path, Language::Python)
            .filter(|path| *path != r.file_path)?;
        if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && rest.len() > 1 {
            return self.call_through_modules(r, ctx, module_path, path, &rest);
        }
        self.python_bound(ctx, &path, rest[0])
    }
}
