use crate::context::ResolutionContext;
use crate::import_text::python_star_exports;

pub fn python_star_allows(file: &str, name: &str, ctx: &dyn ResolutionContext) -> bool {
    match ctx
        .read_file(file)
        .and_then(|content| python_star_exports(&content))
    {
        Some(names) => names.contains(name),
        None => !name.starts_with('_'),
    }
}
