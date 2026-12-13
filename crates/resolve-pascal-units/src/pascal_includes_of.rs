//! `pascal_includes_of`: the include files a Pascal file pulls in.

use std::rc::Rc;
use std::sync::OnceLock;

use resolve_base_model::context::{file_lines, ResolutionContext};
use regex::Regex;

use crate::is_pascal_source::is_pascal_source;
use crate::nearest_file::nearest_file;
use crate::pascal_project_files::pascal_project_files;
use resolve_pascal_outline::PascalMemo;

fn has_include_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\{\$i(?:nclude)?\s").expect("literal regex"))
}

fn include_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\{\$(?:I|INCLUDE)\s+['"]?([^'"}\s*]+)"#).expect("literal regex"))
}

/// The files a Pascal source's `{$I name.inc}` and `{$INCLUDE name}` directives name, in the order written, each
/// the project file of that base name nearest it (`.inc` added to a name without an extension); never the file
/// itself. Empty for a file that is not a Pascal source (the fork's `includesOf`, pascal-scope.ts:909-929).
pub(crate) fn pascal_includes_of(path: &str, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Rc<[String]> {
    let hit = memo.includes.borrow().get(path).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let mut includes: Vec<String> = Vec::new();
    if is_pascal_source(path) {
        let lines = file_lines(ctx, path).unwrap_or_default();
        for text in lines.iter().filter(|t| t.contains("{$") && has_include_re().is_match(t)) {
            for written in include_re().captures_iter(text) {
                let written = written[1].replace('\\', "/");
                let mut name = written[written.rfind('/').map_or(0, |cut| cut + 1)..].to_lowercase();
                if !name.contains('.') {
                    name.push_str(".inc");
                }
                let same = pascal_project_files(ctx, memo).get(&name).map_or(&[][..], Vec::as_slice);
                if let Some(inc) = nearest_file(same, path).filter(|inc| inc != path && !includes.contains(inc)) {
                    includes.push(inc);
                }
            }
        }
    }
    let includes: Rc<[String]> = includes.into();
    memo.includes.borrow_mut().insert(path.to_string(), Rc::clone(&includes));
    includes
}
