//! `split_parameters`: the parameters of a parameter list (4fdda779, override-parameters.ts:340-351).

use crate::top_level_index::top_level_index;

/// The parameters of a list, at its top-level commas, each trimmed and blank ones left out.
pub(crate) fn split_parameters(list: &str) -> Vec<&str> {
    let mut params = Vec::new();
    let mut rest = list;
    loop {
        let comma = top_level_index(rest.as_bytes(), |i| rest.as_bytes()[i] == b',');
        let param = comma.map_or(rest, |c| &rest[..c]).trim();
        if !param.is_empty() {
            params.push(param);
        }
        let Some(comma) = comma else {
            return params;
        };
        rest = &rest[comma + 1..];
    }
}
