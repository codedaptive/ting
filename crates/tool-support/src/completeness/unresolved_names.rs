use std::cmp::Reverse;
use std::collections::HashMap;

use ::store::reference_tail::reference_name_tail;

pub fn unresolved_names<'a, 'r>(
    names: &[&'a str],
    references: impl IntoIterator<Item = (&'r str, &'r str)>,
) -> Vec<&'a str> {
    let mut counts: HashMap<_, _> = names.iter().map(|&name| (name, 0usize)).collect();
    for (full, kind) in references {
        if let Some(count) = counts.get_mut(full) {
            *count += 1;
        }
        let tail = reference_name_tail(full, Some(kind));
        if tail != full {
            if let Some(count) = counts.get_mut(tail.as_str()) {
                *count += 1;
            }
        }
    }
    let mut named: Vec<_> = names.iter().copied().filter(|name| counts[name] > 0).collect();
    named.sort_by_key(|name| Reverse(counts[name]));
    named
}
