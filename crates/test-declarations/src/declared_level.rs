use crate::CommentForms;

pub fn declared_level(text: &str, forms: &CommentForms) -> Option<String> {
    let mut rest = text.trim_start_matches('\u{feff}');
    if rest.starts_with("#!") && !rest.starts_with("#![") {
        rest = rest.split_once('\n')?.1;
    }
    loop {
        rest = rest.trim_start();
        if let Some((open, close)) = forms.blocks.iter().find(|(open, _)| rest.starts_with(open)) {
            let (body, tail) = rest[open.len()..].split_once(close)?;
            if !body.contains('\n') && tail.lines().next().unwrap_or("").trim().is_empty() {
                if let Some(level) = declaration(body) {
                    return Some(level);
                }
            }
            rest = tail;
            continue;
        }
        let comment = forms.line.iter().find_map(|marker| rest.strip_prefix(marker))?;
        let (line, tail) = comment.split_once('\n').unwrap_or((comment, ""));
        if let Some(level) = declaration(line) {
            return Some(level);
        }
        rest = tail;
    }
}

fn declaration(body: &str) -> Option<String> {
    let mut words = body.split_whitespace();
    if words.next()? != "codechi:test" {
        return None;
    }
    let level = words.next()?;
    (words.next().is_none()
        && level.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
        .then(|| level.to_owned())
}
