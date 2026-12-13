//! A method follow-up names its lexical owner when that owner is an identifier rather than a path.

pub fn follow_up_name(name: &str, kind: &str, qualified_name: Option<&str>) -> String {
    if kind != "method" {
        return name.to_string();
    }
    let Some(qualified) = qualified_name else {
        return name.to_string();
    };
    let parts = qualified.split("::").collect::<Vec<_>>();
    let owner = parts.len().checked_sub(2).and_then(|i| parts.get(i)).copied().unwrap_or("");
    let valid = owner.as_bytes().first().is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, b'_' | b'$'))
        && owner.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$'));
    if valid {
        format!("{owner}.{name}")
    } else {
        name.to_string()
    }
}
