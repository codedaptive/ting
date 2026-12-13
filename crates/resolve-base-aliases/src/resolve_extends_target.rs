//! `resolve_extends_target`: find the config an `extends` value names.

use std::path::Path;

use super::lexical_root_relative::lexical_root_relative;
use super::walk_up_steps::walk_up_steps;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths::dir_of;
use resolve_base_paths::escapes_root;
use resolve_base_paths::join_path;
use resolve_base_paths::lexical_normalize;
use resolve_base_paths::node_is_absolute;

/// The fork's `${base}.json` as a project-relative path, its `base` from `path.resolve` for an absolute, `./` or `../`
/// value (path-aliases.ts:160-161) and from `path.join` in the package walk (:169-170). When `base` ends in a name, it
/// is `{base}.json`. When it ends in the root or `..` (`""`, `..`, `../..`), the fork's absolute base has no trailing
/// name, so ".json" goes on the absolute lexical form of `root/base`: root `/a/b` gives `../b.json` for
/// `""` and `../../.json` (the fork's `/.json`) for `../..`. With no project root, or a root that cannot be made
/// absolute, it is `{base}.json`.
fn json_probe(base: &str, root: Option<&Path>) -> String {
    let last = base.rsplit('/').next().unwrap_or(base);
    let named = !last.is_empty() && last != "..";
    let resolved = root.filter(|_| !named).and_then(|root| {
        let mut text = lexical_normalize(&std::path::absolute(root.join(base)).ok()?).into_os_string();
        text.push(".json");
        lexical_root_relative(root, Path::new(&text))
    });
    resolved.unwrap_or_else(|| format!("{base}.json"))
}

/// The first of `base`, the `.json` probe (`json_probe`) and `base/tsconfig.json` that can be read, the fork's probe
/// list (path-aliases.ts:161, :170). The fork's `resolveExtendsTarget` (path-aliases.ts:150-177)
/// probes with `fs.statSync` and no containment, so an `extends` outside the root is followed; `read_file` is not
/// held to the root, where `file_exists` is. A config that is not UTF-8 counts as missing here, so the next candidate
/// is taken; the fork's `statSync` selects it, and its lossy `utf-8` read (path-aliases.ts:237) may still parse it.
fn first_file(ctx: &dyn ResolutionContext, base: &str, root: Option<&Path>) -> Option<String> {
    let index = join_path(base, "tsconfig.json");
    [base.to_string(), json_probe(base, root), index]
        .into_iter()
        .find(|c| ctx.read_file(c).is_some())
}

/// Locates an `extends` target the way the fork's `resolveExtendsTarget` does (path-aliases.ts:150-176). A missing
/// `.json` is implied and a directory means its `tsconfig.json`; every branch probes through `first_file` with the
/// project root, so a base naming the root or an ancestor gets the fork's `${path.resolve(...)}.json`
/// (path-aliases.ts:159-161).
/// - An absolute value (`path.isAbsolute` on the platform's rule, :159; on win32 a leading `/` or `\`, or a drive
///   with a separator) is joined onto `ctx.project_root()` and made project-relative lexically
///   (`lexical_root_relative`; on win32 a value on another drive keeps its absolute text); with no project root it is
///   not followed. A rooted value without a drive takes the root's drive, as the fork's `path.resolve(fromDir, spec)`
///   (path-aliases.ts:160) takes `fromDir`'s: the same drive for every config under the root.
/// - A `./` or `../` value is relative to the referencing config's directory `from_dir`.
/// - Anything else is a package: `node_modules/<spec>` is probed in `from_dir` and then in each parent up to and
///   including the file-system root, where the fork's `path.dirname(dir) === dir` ends the walk; each step uses the
///   same probe list (:167-175). Each step goes up by `join_path(dir, "..")`, so the walk climbs past the project root
///   into `../` paths. With no project root the file-system root is unknown, and the walk ends at the project root
///   (`""`).
pub(super) fn resolve_extends_target(
    ctx: &dyn ResolutionContext,
    spec: &str,
    from_dir: &str,
) -> Option<String> {
    let root = ctx.project_root();
    let root = root.as_deref();
    if node_is_absolute(spec, cfg!(windows)) {
        let base = root.and_then(|root| lexical_root_relative(root, &root.join(spec)))?;
        return first_file(ctx, &base, root);
    }
    if spec.starts_with("./") || spec.starts_with("../") {
        return first_file(ctx, &join_path(from_dir, spec), root);
    }
    let package = format!("node_modules/{spec}");
    let probe = |dir: String| first_file(ctx, &join_path(&dir, &package), root);
    match root {
        Some(root) => std::iter::successors(Some(from_dir.to_string()), |dir| Some(join_path(dir, "..")))
            .take(walk_up_steps(root, from_dir)? + 1)
            .find_map(probe),
        None => std::iter::successors(Some(from_dir.to_string()), |dir| {
            (!dir.is_empty() && !escapes_root(dir)).then(|| dir_of(dir).to_string())
        })
        .find_map(probe),
    }
}
