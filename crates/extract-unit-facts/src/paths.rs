use super::{BTreeMap, Node, Text};
use resolve_base_paths::{dir_of, escapes_root, join_path, normalize_path};

pub fn assign(node: Node, file: &str, source: Text, vars: &mut BTreeMap<String, String>) {
    let Some(key) = node.child_by_field_name("left") else {
        return;
    };
    let key = source(key);
    let v = node
        .child_by_field_name("right")
        .and_then(|n| value(n, file, source, vars));
    if let Some(v) = v {
        vars.insert(key.into(), v);
    } else {
        vars.remove(key);
    }
}

fn parent(path: &str) -> Option<String> {
    (!path.is_empty()).then(|| dir_of(path).to_string())
}

/// Evaluate only path constructors, literal components and assignments already seen. Never run Python.
pub fn value(n: Node, file: &str, s: Text, vars: &BTreeMap<String, String>) -> Option<String> {
    let eval = |x| value(x, file, s, vars);
    let t = s(n);
    if let Some(path) = vars.get(t) {
        return Some(path.clone());
    }
    let path = match n.kind() {
        "identifier" if t == "__file__" => file.into(),
        "string" if t.starts_with(['\'', '"']) && !t.contains('\\') => t[1..t.len() - 1].into(),
        "parenthesized_expression" => eval(n.named_child(0)?)?,
        "attribute" if t.ends_with(".parent") => parent(&eval(n.child_by_field_name("object")?)?)?,
        "subscript" => {
            let expr = n.child_by_field_name("value")?;
            if !s(expr).ends_with(".parents") {
                return None;
            }
            let mut base = eval(expr.child_by_field_name("object")?)?;
            let depth = s(n.child_by_field_name("subscript")?).parse::<usize>().ok()?;
            for _ in 0..=depth {
                base = parent(&base)?;
            }
            base
        }
        "binary_operator" if s(n.child(1)?) == "/" => {
            let left = eval(n.child_by_field_name("left")?)?;
            let right = n.child_by_field_name("right")?;
            if right.kind() != "string" {
                return None;
            }
            join_path(&left, s(right).trim_matches(['\'', '"']))
        }
        "call" => {
            let f = n.child_by_field_name("function")?;
            let args = n.child_by_field_name("arguments")?;
            match s(f) {
                "str" | "Path" | "pathlib.Path" | "os.path.abspath" | "os.path.realpath" => {
                    eval(args.named_child(0)?)?
                }
                "os.path.dirname" => parent(&eval(args.named_child(0)?)?)?,
                "os.path.join" => {
                    let mut path = eval(args.named_child(0)?)?;
                    for i in 1..args.named_child_count() {
                        let part = args.named_child(i)?;
                        if part.kind() != "string" {
                            return None;
                        }
                        path = join_path(&path, s(part).trim_matches(['\'', '"']));
                    }
                    path
                }
                f_name if f_name.ends_with(".resolve") => eval(f.child_by_field_name("object")?)?,
                _ => return None,
            }
        }
        _ => return None,
    };
    let normalized = normalize_path(&path);
    (!path.starts_with('/') && !escapes_root(&normalized)).then_some(normalized)
}

/// Leave an imported path constant for the resolver, retaining only literal suffixes.
pub fn symbolic(n: Node, s: Text) -> Option<(String, String)> {
    let mut node = n;
    if node.kind() == "call" && s(node.child_by_field_name("function")?) == "str" {
        node = node.child_by_field_name("arguments")?.named_child(0)?;
    }
    let mut suffix = vec![];
    while node.kind() == "binary_operator" && s(node.child(1)?) == "/" {
        let right = node.child_by_field_name("right")?;
        if right.kind() != "string" {
            return None;
        }
        suffix.push(s(right).trim_matches(['\'', '"']));
        node = node.child_by_field_name("left")?;
    }
    suffix.reverse();
    (node.kind() == "identifier").then(|| (s(node).into(), suffix.join("/")))
}
