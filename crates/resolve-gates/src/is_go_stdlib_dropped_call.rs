//! `is_go_stdlib_dropped_call`: is a Go reference a call into the standard library rather than the project?

use resolve_go_types::go_written_type;
use resolve_go_memo::is_go_stdlib_package;
use resolve_go_values::{go_asserted_local_type, go_local_value_of};
use resolve_go_qualifiers::go_ref_local_decl;
use resolve_go_memo::GoMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{EdgeKind, Language, ReferenceKind};

/// Whether the driver drops `r` before any matching as a Go standard-library package reference (fork
/// `isBuiltInOrExternal`, Go part, index.ts:3830-3846). The first segment `pkg` of a dotted Go name decides, for
/// every segment after it (`fmt.Println` and `http.DefaultClient.Do` alike): `pkg` is a standard-library package name
/// (`is_go_stdlib_package`), the file imports no project package under it (`isGoProjectPackage`, index.ts:3733-3737),
/// no local asserted to a type `go_written_type` can tell is named `pkg` (`isGoAssertedLocal`, name-matcher.ts
/// :26174-26177: `parser, ok := b.(balancer.ConfigParser)`), and a call is not made on a parameter or local named
/// `pkg` that may hold a project value (`isGoProjectLocalCall`, :26208-26214: `context.Abort()` in
/// `func(context *Context)`). The fork's same gate also drops a bare predeclared name (`GO_BUILT_INS`, index.ts:3847);
/// that part is not ported here.
pub fn is_go_stdlib_dropped_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext, go: &GoMemo) -> bool {
    if r.language != Language::Go {
        return false;
    }
    let Some((pkg, _)) = r.reference_name.split_once('.').filter(|(pkg, _)| !pkg.is_empty()) else {
        return false;
    };
    let project_package = || {
        go.packages
            .imports(ctx, &r.file_path)
            .iter()
            .any(|i| i.local_name == pkg && go.packages.package_dir(ctx, &i.source, &r.file_path).is_some())
    };
    let asserted_local =
        || go_asserted_local_type(pkg, r, ctx, go).is_some_and(|w| go_written_type(&w, r, ctx, go).is_some());
    let project_local_call = || {
        r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
            && go_ref_local_decl(pkg, r, ctx, go).is_some_and(|local| go_local_value_of(pkg, &local, r, ctx, go).is_some())
    };
    is_go_stdlib_package(pkg) && !project_package() && !asserted_local() && !project_local_call()
}
