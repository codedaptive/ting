use super::c_macro_rename_reach::c_macro_rename_reach;
use super::cpp_alias_reach::cpp_alias_reach;
use super::csharp_global_using_reach::csharp_global_using_reach;
use super::dart_directive_reach::dart_directive_reach;
use super::holds_cross_file_directive::holds_cross_file_directive;
use super::python_fixture_reach::python_fixture_reach;
use super::python_write_reach::python_write_reach;
use super::old_file_view::OldFileView;
use super::AmbientReach;
use crate::cpp::is_cpp_alias_file;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Language, Node};

type Helper = fn(&dyn ResolutionContext, &dyn ResolutionContext, &str) -> AmbientReach;

pub fn ambient_reach(
    ctx: &dyn ResolutionContext,
    path: &str,
    before: &[Node],
    after: &[Node],
    before_text: Option<&str>,
) -> AmbientReach {
    let mut reach = AmbientReach::default();
    let Some(node) = after.first().or_else(|| before.first()) else {
        return reach;
    };
    if !before.is_empty() && before_text.is_none() {
        if is_cpp_alias_file(path) {
            reach.unknown.extend([Language::C, Language::Cpp]);
        } else if holds_cross_file_directive(node.language, path) {
            reach.unknown.insert(node.language);
        }
        return reach;
    }
    let old = OldFileView { inner: ctx, path, before, text: before_text };
    for helper in [cpp_alias_reach as Helper, c_macro_rename_reach].iter().chain(language_helpers(node.language)) {
        let result = helper(&old, ctx, path);
        reach.target_names.extend(result.target_names);
        reach.parked_keys.extend(result.parked_keys);
        reach.unknown.extend(result.unknown);
    }
    reach
}

fn language_helpers(language: Language) -> &'static [Helper] {
    match language {
        Language::Python => &[python_write_reach, python_fixture_reach],
        Language::Csharp => &[csharp_global_using_reach],
        Language::Dart => &[dart_directive_reach],
        _ => &[],
    }
}
