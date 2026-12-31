use super::cache_key::cache_key;
use super::js_import_resolver::JsImportResolver;
use crate::context::ResolutionContext;
use crate::import_path::{build_python_module_index, resolve_python_loaded_path};
use crate::python::{python_enclosing_functions, python_import_module_path};
use crate::types::{ImportMapping, UnresolvedRef};
use ::shared::{EdgeKind, Language, Node, ReferenceKind};

impl JsImportResolver {
    pub(super) fn module_member_through(
        &self,
        r: &UnresolvedRef,
        imp: &ImportMapping,
        receiver: &str,
        ctx: &dyn ResolutionContext,
    ) -> Option<Node> {
        let skip = member_offset(r, imp, receiver)?;
        let module_path = python_import_module_path(imp);
        let rest: Vec<&str> = r.reference_name[skip..].split('.').collect();
        if !imp.is_namespace && self.python_package_binds(imp, &r.file_path, ctx) {
            return None;
        }
        let path = match module_path.strip_prefix("file:") {
            Some(load) => self.loaded_module(load, r, ctx),
            None => self.resolve_path(ctx, &module_path, &r.file_path, Language::Python),
        }
        .filter(|path| *path != r.file_path)?;
        if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && rest.len() > 1 {
            return self.call_through_modules(r, ctx, module_path, path, &rest);
        }
        self.python_bound(ctx, &path, rest[0])
    }

    fn loaded_module(
        &self,
        load: &str,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<String> {
        let (start, rest) = load.split_once(':')?;
        let (end, location) = rest.split_once(':')?;
        let line = usize::try_from(r.line).ok()?;
        let end = end.parse::<usize>().ok()?;
        if line >= end {
            return None;
        }
        if line <= start.parse::<usize>().ok()?
            && (end != usize::MAX || python_enclosing_functions(r, ctx).is_empty())
        {
            return None;
        }
        let from = if location.starts_with("./") {
            r.file_path.as_str()
        } else {
            ""
        };
        let key = cache_key(from, Language::Python, &format!("file:{location}"));
        if let Some(hit) = self.paths.borrow().get(&key) {
            return hit.clone();
        }
        let index = self.python_modules.get_or_init(|| build_python_module_index(ctx));
        let path = resolve_python_loaded_path(location, &r.file_path, index);
        self.paths.borrow_mut().insert(key, path.clone());
        path
    }
}

fn member_offset(r: &UnresolvedRef, imp: &ImportMapping, receiver: &str) -> Option<usize> {
    let spelled_out = imp.is_namespace
        && imp.source.contains('.')
        && imp.source.rsplit('.').next() == Some(imp.local_name.as_str())
        && r.reference_name
            .strip_prefix(imp.source.as_str())
            .is_some_and(|after| after.starts_with('.'));
    if spelled_out {
        return Some(imp.source.len() + 1);
    }
    (imp.local_name == receiver).then_some(receiver.len() + 1)
}
