use ::resolve_base::context::ResolutionContext;
use ::shared::NodeKind;

pub(crate) fn python_spec_location_files(
    location: &str,
    from_file: &str,
    ctx: &dyn ResolutionContext,
) -> Vec<String> {
    let Some((path, sibling)) = location_path(location.trim(), from_file) else {
        return Vec::new();
    };
    let name = path.rsplit('/').next().unwrap_or_default();
    if !name.ends_with(".py") {
        return Vec::new();
    }
    let suffix = format!("/{path}");
    let mut files: Vec<_> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|node| node.kind == NodeKind::File)
        .map(|node| node.file_path)
        .filter(|file| file == &path || (!sibling && file.ends_with(&suffix)))
        .collect();
    files.sort();
    files.dedup();
    files
}

fn location_path(mut text: &str, from_file: &str) -> Option<(String, bool)> {
    if let Some((_, args)) = text.rsplit_once("with_name(") {
        let (prefix, name) = trailing_literal(args.strip_suffix(')')?.trim())?;
        if !prefix.is_empty() || name.contains('/') {
            return None;
        }
        let path = match from_file.rsplit_once('/') {
            Some((dir, _)) => format!("{dir}/{name}"),
            None => name.to_owned(),
        };
        return Some((path, true));
    }
    let mut parts = Vec::new();
    while let Some((prefix, literal)) = trailing_literal(text) {
        parts.extend(literal.rsplit('/').filter(|part| !part.is_empty()));
        if prefix.is_empty() {
            break;
        }
        text = prefix.strip_suffix('/')?.trim_end();
    }
    parts.reverse();
    Some((parts.join("/"), false))
}

fn trailing_literal(text: &str) -> Option<(&str, &str)> {
    let quote = text.chars().next_back().filter(|c| matches!(c, '\'' | '"'))?;
    let (prefix, literal) = text.strip_suffix(quote)?.rsplit_once(quote)?;
    Some((prefix.trim_end(), literal))
}
