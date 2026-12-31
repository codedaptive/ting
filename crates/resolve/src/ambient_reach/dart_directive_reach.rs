use super::AmbientReach;
use crate::name_match::dart_library::{
    exports_of, library_of, members_of, read_dart_directives, resolve_dart_uri, DartDirectives,
    LibraryCx,
};
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Language, NodeKind};
use std::collections::{HashMap, HashSet};

pub(crate) fn dart_directive_reach(
    old: &dyn ResolutionContext,
    new: &dyn ResolutionContext,
    path: &str,
) -> AmbientReach {
    let before = read_dart_directives(&old.read_file(path).unwrap_or_default());
    let after = read_dart_directives(&new.read_file(path).unwrap_or_default());
    let mut reach = AmbientReach::default();
    if before.library_name != after.library_name || before.parts != after.parts {
        reach.unknown.insert(Language::Dart);
    }
    for (ctx, current, other) in [(old, &before, &after), (new, &after, &before)] {
        let mut files = HashSet::new();
        let part_of_changed = current.part_of != other.part_of;
        if part_of_changed {
            reach.unknown.insert(Language::Dart);
            files.insert(path.to_owned());
        }
        if current.exports != other.exports || current.imports != other.imports {
            LibraryCx::with(ctx, &ExactNameMemo::default(), |cx| {
                collect_declaring_files(path, current, other, cx, &mut files);
            });
        }
        for file in files {
            reach.target_names.extend(ctx.get_nodes_in_file(&file).into_iter().filter_map(|node| {
                match node.kind {
                    NodeKind::File | NodeKind::Import | NodeKind::Export | NodeKind::Parameter => None,
                    _ => Some(node.name),
                }
            }));
        }
    }
    reach.parked_keys.clone_from(&reach.target_names);
    reach
}

fn collect_declaring_files(
    path: &str,
    current: &DartDirectives,
    other: &DartDirectives,
    cx: &mut LibraryCx<'_>,
    files: &mut HashSet<String>,
) {
    let exports = current.exports.iter().filter(|d| !other.exports.contains(d));
    let mut imports = current.imports.iter().filter(|d| !other.imports.contains(d)).peekable();
    let shared = imports.peek().is_some()
        && library_of(path, cx).is_some_and(|library| members_of(&library, cx).len() > 1);
    for uri in exports.chain(imports.filter(|_| shared)).flat_map(|d| &d.uris) {
        for target in resolve_dart_uri(path, uri, cx) {
            let Some(library) = library_of(&target, cx) else {
                continue;
            };
            let (namespace, _) = exports_of(&library, cx, &mut HashMap::new());
            files.extend(namespace.keys().cloned());
        }
    }
}
