//! `ScalaSite::admits_bare`.

use resolve_scala_types::scala_enclosing_types;
use crate::scala_imported_supertypes::scala_imported_supertypes;
use crate::scala_imports::ScalaImports;
use resolve_scala_types::scala_local_binder;
use crate::scala_member_kinds::SCALA_MEMBER_KINDS;
use crate::scala_site::ScalaSite;
use shared_model::Node;

impl ScalaSite<'_> {
    /// Fork `name-matcher.ts:7701-7727`. A name the enclosing definition binds is that local: only a candidate
    /// inside the binder is kept (`f(true)` is not a case class's field `f`). Otherwise a non-member, an unowned
    /// member or one in the site's file is kept, and a member of another file is kept when its owner is imported
    /// (`import Owner._`, `import Owner.{name}`), when the file imports through a value (whose type it does not say),
    /// when its owner is a supertype of what the file imports or sits in, or when it is one of the types around the
    /// site or their supertypes; at a top-level site, every member is kept.
    pub(crate) fn admits_bare(&self, n: &Node) -> bool {
        let (r, ctx) = (self.r, self.ctx);
        let binder = self.binder.get_or_init(|| {
            scala_local_binder(&r.reference_name, r, ctx).map(|b| (b.start_line, b.end_line))
        });
        if let Some((start, end)) = *binder {
            return n.file_path == r.file_path && n.start_line >= start && n.end_line <= end;
        }
        if !SCALA_MEMBER_KINDS.contains(&n.kind) || n.file_path == r.file_path {
            return true;
        }
        let Some((path, _)) = n.qualified_name.rsplit_once("::") else {
            return true;
        };
        let owner = path.rsplit("::").next().unwrap_or(path);
        let file = self.memo.file(ctx, &r.file_path);
        let source = file.as_deref().map_or("", |f| f.text.as_str());
        let imports = self.imports.get_or_init(|| ScalaImports::read(source));
        if imports.owners.iter().any(|o| o == owner)
            || imports.members.contains(&format!("{owner}.{}", r.reference_name))
            || !imports.values.is_empty()
        {
            return true;
        }
        if self
            .imported_supertypes
            .get_or_init(|| scala_imported_supertypes(source, &imports.owners, ctx, self.memo))
            .contains(owner)
        {
            return true;
        }
        self.enclosing_types
            .get_or_init(|| scala_enclosing_types(r, ctx))
            .as_ref()
            .is_none_or(|types| types.contains(owner))
    }
}
