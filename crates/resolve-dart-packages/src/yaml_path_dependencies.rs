//! `yaml_path_dependencies`: the `path:` a pubspec gives one dependency.

/// The `path:` values a pubspec's text gives its dependency `name` (fork `yamlPathDependencies`,
/// `dart-libraries.ts:466-492`): written as a block (an indented `name:`, then `path: x` at its first child
/// indent) or a flow mapping (`name: {path: x}`). A git dependency's `path:` sits inside its `git:` mapping, one level
/// deeper, so it does not count. Values may be quoted; a `#` comment ends a line.
pub(crate) fn yaml_path_dependencies(text: &str, name: &str) -> Vec<String> {
    let lines: Vec<&str> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some((indent, value)) = key_line(line).filter(|(_, key, _)| *key == name).map(|(i, _, v)| (i, v)) else {
            continue;
        };
        let value = uncommented(value).trim();
        if !value.is_empty() {
            let flow = value.starts_with('{') && value.ends_with('}') && !value[1..value.len() - 1].contains(['{', '}']);
            out.extend(flow.then(|| flow_path(value)).flatten());
            continue;
        }
        let mut child_indent = None;
        for child in &lines[i + 1..] {
            if child.trim_start_matches([' ', '\t']).is_empty() || child.trim_start_matches([' ', '\t']).starts_with('#') {
                continue;
            }
            let depth = child.len() - child.trim_start_matches([' ', '\t']).len();
            if depth <= indent {
                break;
            }
            if *child_indent.get_or_insert(depth) == depth {
                out.extend(path_value(child.trim_start_matches([' ', '\t']), &['#']));
            }
        }
    }
    out
}

/// The fork's `^([ \t]+)(['"]?)([A-Za-z_]\w*)\2[ \t]*:(?:[ \t]+(.*))?$`: the indent's length, the key and the value
/// of an indented `key:` line.
fn key_line(line: &str) -> Option<(usize, &str, &str)> {
    let rest = line.trim_start_matches([' ', '\t']);
    let indent = line.len() - rest.len();
    let quote = rest.chars().next().filter(|c| *c == '\'' || *c == '"');
    let rest = quote.map_or(rest, |q| &rest[q.len_utf8()..]);
    let len = rest.bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_').count();
    let key = &rest[..len];
    let rest = quote.map_or(Some(&rest[len..]), |q| rest[len..].strip_prefix(q))?;
    let rest = rest.trim_start_matches([' ', '\t']).strip_prefix(':')?;
    let value = rest.trim_start_matches([' ', '\t']);
    let spaced = value.len() < rest.len() || rest.is_empty();
    (indent > 0 && key.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && spaced).then_some((indent, key, value))
}

/// The value without the fork's `(?:^|[ \t])#.*$`: from the first `#` at its start or after a space or tab.
fn uncommented(value: &str) -> &str {
    let cut = value.char_indices().find(|&(at, c)| c == '#' && (at == 0 || value[..at].ends_with([' ', '\t'])));
    cut.map_or(value, |(at, _)| value[..at].trim_end_matches([' ', '\t']))
}

/// The fork's `[{,][ \t]*path[ \t]*:…` in a flow mapping: the first `path:` value after a `{` or a `,`.
fn flow_path(value: &str) -> Option<String> {
    value
        .match_indices(['{', ','])
        .find_map(|(at, _)| path_value(value[at + 1..].trim_start_matches([' ', '\t']), &[',', '}']))
}

/// The value of a `path[ \t]*:[ \t]*` at the start of `s`: a double- or single-quoted string, else the run up to
/// whitespace or a `stops` character (`None` when that run is empty).
fn path_value(s: &str, stops: &[char]) -> Option<String> {
    let rest = s.strip_prefix("path")?.trim_start_matches([' ', '\t']).strip_prefix(':')?;
    let rest = rest.trim_start_matches([' ', '\t']);
    for quote in ['"', '\''] {
        if let Some(quoted) = rest.strip_prefix(quote).and_then(|inner| inner.find(quote).map(|end| &inner[..end])) {
            return Some(quoted.to_owned());
        }
    }
    let end = rest.find(|c: char| c.is_whitespace() || stops.contains(&c)).unwrap_or(rest.len());
    (end > 0).then(|| rest[..end].to_owned())
}
