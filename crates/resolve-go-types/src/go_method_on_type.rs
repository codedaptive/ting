//! `go_method_on_type`: a method of a Go type, looked up in the package that declares the type.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{Node, ReferenceKind};

use resolve_go_packages::{go_package_dir, go_package_types};
use resolve_go_memo::GoMemo;
use crate::go_alias_target::go_alias_target;
use crate::go_embedded_types::go_embedded_types;
use crate::go_unread_file_declares::go_unread_file_declares;
use resolve_method_on_type::{methods_of, resolve_method_on_type};
use resolve_rank::prefer_call_site_file;
use resolve_type_memo::SwiftMemo;

/// How many alias and embedding hops the in-package lookup follows (the fork's `depth >= 4`).
const MAX_GO_DEPTH: u32 = 4;

/// The method `method_name` of the Go type `type_name` (the Go branch of fork `resolveMethodOnType`,
/// `src/resolution/name-matcher.ts:16357-16360`). With `pkg_dir`, the directory of the package that declares the
/// type, the in-package answer decides whenever it has one (fork `resolveGoMethodInPackage`,
/// `src/resolution/name-matcher.ts:25884-25943`): Go type names are unique only within a package and a type's methods
/// are declared in its own package, so only that package's `type_name::method_name` methods count (a function value
/// needs exactly one; the call site's file first). With none, a method declared in a file of the package the index
/// couldn't read is missing and nothing stands for it; else the method the type's alias target or one of its embedded
/// types has, followed four hops deep. The in-package answer is undefined when the package declares no such type, or
/// only aliases of no project type: then, as without `pkg_dir`, `resolve_method_on_type` looks the method up by name,
/// and its supertype walk starts its own depth count and does not come back into the package lookup.
#[allow(clippy::too_many_arguments)]
pub fn go_method_on_type(
    type_name: &str,
    method_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    pkg_dir: Option<&str>,
    confidence: f64,
    by: ResolvedBy,
    depth: u32,
) -> Option<ResolvedRef> {
    let lookup = Lookup { method_name, r, ctx, go, confidence, by, depth };
    if let Some(scoped) = pkg_dir.and_then(|dir| lookup.in_package(type_name, dir)) {
        return scoped;
    }
    resolve_method_on_type(type_name, method_name, r, ctx, resolve_method_on_type::TypeSearch { memo: &SwiftMemo::default(), resolver: None }, confidence, by)
}

/// What every step of one lookup shares.
struct Lookup<'a> {
    method_name: &'a str,
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    go: &'a GoMemo,
    confidence: f64,
    by: ResolvedBy,
    depth: u32,
}

impl Lookup<'_> {
    /// `resolveGoMethodInPackage`: `None` when undefined, `Some(None)` when the package says there is no such method.
    fn in_package(&self, type_name: &str, dir: &str) -> Option<Option<ResolvedRef>> {
        let own: Vec<Node> = methods_of(type_name, self.method_name, self.r, self.ctx)
            .into_iter()
            .filter(|m| go_package_dir(&m.file_path) == dir)
            .collect();
        if !own.is_empty() {
            if self.r.reference_kind == ReferenceKind::FunctionRef && own.len() != 1 {
                return Some(None);
            }
            let chosen = prefer_call_site_file(own, &self.r.file_path).into_iter().next();
            return Some(chosen.map(|m| ResolvedRef::new(self.r, &m.id, self.confidence, self.by)));
        }
        let types = go_package_types(self.ctx, type_name, dir);
        if types.is_empty() {
            return None;
        }
        // kubernetes' core/v1 generated.pb.go is too large to index, so `Pod`'s own `String` is missing, and
        // `pod.String()` would go to the one its embedded `TypeMeta` has.
        if go_unread_file_declares(type_name, self.method_name, dir, self.ctx, self.go) || self.depth >= MAX_GO_DEPTH {
            return Some(None);
        }
        self.through(&types)
    }

    /// The method an alias target or an embedded type of `types` has. An alias of a type from outside the project
    /// (`type Ctx = context.Context`) or of no named type declares nothing here: when every one is such an alias,
    /// undefined, and the method is looked up by name.
    fn through(&self, types: &[Node]) -> Option<Option<ResolvedRef>> {
        let mut unplaced = 0;
        for t in types {
            if let Some(aliased) = go_alias_target(t, self.ctx, self.go) {
                let Some(a) = aliased else {
                    unplaced += 1;
                    continue;
                };
                if let Some(via) = self.on(&a.name, &a.dir) {
                    return Some(Some(via));
                }
                continue;
            }
            if let Some(via) = go_embedded_types(t, self.ctx, self.go).iter().find_map(|e| self.on(&e.name, &e.dir)) {
                return Some(Some(via));
            }
        }
        (unplaced != types.len()).then_some(None)
    }

    /// The method on `type_name` in `dir`, one hop deeper.
    fn on(&self, type_name: &str, dir: &str) -> Option<ResolvedRef> {
        let s = self;
        go_method_on_type(type_name, s.method_name, s.r, s.ctx, s.go, Some(dir), s.confidence, s.by, s.depth + 1)
    }
}
