//! `direct_supertypes`: the supertype names a declaration's own header names.

use crate::word_positions::word_positions;

/// Of `all` (every supertype name a type's simple name has, which covers every type of that name), the ones `header`
/// names as whole words, in the order it names them; all of them, in their order, when there is no header (the fork's
/// `directSupertypes` after its lookups, `name-matcher.ts:14460-14467`): the first base that has the member is the one
/// a call reaches (`class A(B, C)`).
pub(crate) fn direct_supertypes(all: Vec<String>, header: Option<&str>) -> Vec<String> {
    let Some(header) = header else {
        return all;
    };
    let mut named: Vec<(usize, String)> =
        all.into_iter().filter_map(|t| Some((*word_positions(header, &t).first()?, t))).collect();
    named.sort_by_key(|(at, _)| *at);
    named.into_iter().map(|(_, t)| t).collect()
}
