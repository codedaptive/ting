use super::class_member_names::class_member_names;
use super::AmbientReach;
use crate::python::fixtures::{fixture_returned_class, is_decorated_fixture, is_pytest_fixture};
use ::resolve_base::context::{file_lines, ResolutionContext};
use ::shared::{Language, NodeKind};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn python_fixture_reach(
    old: &dyn ResolutionContext,
    new: &dyn ResolutionContext,
    path: &str,
) -> AmbientReach {
    let before = fixture_classes(old, path);
    let after = fixture_classes(new, path);
    let mut reach = AmbientReach::default();
    for (ctx, current, other) in [(old, &before, &after), (new, &after, &before)] {
        for (name, classes) in current {
            if other.get(name) == Some(classes) {
                continue;
            }
            for class in classes.iter().flat_map(|name| ctx.get_nodes_by_name(name)) {
                if class.language == Language::Python && class.kind == NodeKind::Class {
                    reach.target_names.extend(class_member_names(ctx, &class));
                }
            }
        }
    }
    reach.parked_keys.clone_from(&reach.target_names);
    reach
}

fn fixture_classes(ctx: &dyn ResolutionContext, path: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut classes = BTreeMap::<String, BTreeSet<String>>::new();
    let lines = file_lines(ctx, path).unwrap_or_default();
    for node in ctx.shared_nodes_in_file(path).iter() {
        if node.language != Language::Python || node.kind != NodeKind::Function {
            continue;
        }
        if !is_pytest_fixture(node, || is_decorated_fixture(node, |walk| walk(&lines))) {
            continue;
        }
        if let Some(class) = fixture_returned_class(node, ctx) {
            classes.entry(node.name.clone()).or_default().insert(class);
        }
    }
    classes
}
