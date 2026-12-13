use super::balanced_end;
use super::split_glob;
use super::GlobNode;

/// Apply the supported picomatch safety rewrites: flatten character-star branches or make risky syntax literal.
pub(super) fn rewrite_repeated_extglob(literal: &[u16]) -> Option<GlobNode> {
    let branches: Vec<_> = split_glob(&literal[2..literal.len() - 1], 124)
        .into_iter()
        .map(trim)
        .collect();
    if branches.len() > 1
        && (branches
            .iter()
            .any(|b| b.is_empty() || b.iter().all(|u| matches!(u, 42 | 63)))
            || overlapping(&branches))
    {
        return Some(GlobNode::Literal(literal.to_vec()));
    }
    let mut chars = Vec::new();
    let mut saw_star = false;
    let mut combinable = true;
    for branch in branches {
        if let Some(stars) = star_chars(branch) {
            saw_star = true;
            chars.extend(stars);
            continue;
        }
        if let Some(plain) = simple(branch) {
            if plain.len() == 1 {
                chars.extend(plain);
                continue;
            }
        }
        combinable = false;
        if matches!(branch.first(), Some(42 | 43))
            && branch.get(1) == Some(&40)
            && balanced_end(branch, 1, 40, 41) == branch.len().checked_sub(1)
        {
            return Some(GlobNode::Literal(literal.to_vec()));
        }
    }
    if !saw_star {
        return None;
    }
    if !combinable {
        return Some(GlobNode::Literal(literal.to_vec()));
    }
    Some(GlobNode::Repeat {
        body: Box::new(GlobNode::Class {
            ranges: chars.into_iter().map(|u| (u, u)).collect(),
            negated: false,
        }),
        minimum: 0,
        once: false,
    })
}

fn simple(mut branch: &[u16]) -> Option<Vec<u16>> {
    branch = trim(branch);
    while branch.starts_with(&[64, 40])
        && balanced_end(branch, 1, 40, 41) == branch.len().checked_sub(1)
    {
        branch = &branch[2..branch.len() - 1];
    }
    let mut value = Vec::new();
    let mut escaped = false;
    for unit in branch {
        if escaped {
            value.push(*unit);
            escaped = false;
            continue;
        }
        if *unit == 92 {
            escaped = true;
            continue;
        }
        if matches!(unit, 63 | 42 | 43 | 64 | 33 | 40 | 41 | 91 | 93 | 123 | 125) {
            return None;
        }
        value.push(*unit);
    }
    Some(value)
}

fn star_chars(mut branch: &[u16]) -> Option<Vec<u16>> {
    let mut chars = Vec::new();
    while !branch.is_empty() {
        if !branch.starts_with(&[42, 40]) {
            return None;
        }
        let end = balanced_end(branch, 1, 40, 41)?;
        let value = simple(&branch[2..end])?;
        if value.len() != 1 {
            return None;
        }
        chars.extend(value);
        branch = &branch[end + 1..];
    }
    if chars.is_empty() {
        None
    } else {
        Some(chars)
    }
}

fn overlapping(branches: &[&[u16]]) -> bool {
    let values: Vec<_> = branches
        .iter()
        .filter_map(|b| simple(b))
        .filter(|b| !b.is_empty())
        .collect();
    for (index, a) in values.iter().enumerate() {
        for b in values.iter().skip(index + 1) {
            if a.iter().all(|u| *u == a[0]) && b.iter().all(|u| *u == a[0]) {
                return true;
            }
        }
    }
    false
}

fn trim(mut branch: &[u16]) -> &[u16] {
    // JavaScript's String.trim whitespace and line terminator units, used by the safety analysis.
    let whitespace = |u: &u16| matches!(u, 9..=13 | 32 | 160 | 5760 | 8192..=8202 | 8232 | 8233 | 8239 | 8287 | 12288 | 65279);
    while branch.first().is_some_and(whitespace) {
        branch = &branch[1..];
    }
    while branch.last().is_some_and(whitespace) {
        branch = &branch[..branch.len() - 1];
    }
    branch
}
