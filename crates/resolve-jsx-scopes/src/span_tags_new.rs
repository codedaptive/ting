//! `SpanTags::new`: the fork's `spanTags` (4fdda779 callback-synthesizer.ts:2307-2323).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use resolve_jsx_candidates::has_markup;
use crate::jsx_tags::jsx_tags;
use resolve_jsx_syntax::opens_tag;
use crate::span_tags::SpanTags;
use resolve_jsx_syntax::written_bare;

impl SpanTags {
    /// The tags `src`, a parent's lines from `start_line`, holds; none unless it holds `</` or `/>`.
    pub fn new(src: String, start_line: u32) -> Self {
        let mut tags: Vec<(String, u32)> = Vec::new();
        let mut bare = HashSet::new();
        if has_markup(&src) {
            let mut index: HashMap<&str, usize> = HashMap::new();
            let mut line = start_line;
            let mut counted = 0;
            for (at, name) in jsx_tags(&src) {
                line += u32::try_from(src[counted..at].matches('\n').count()).unwrap_or(u32::MAX);
                counted = at;
                let first = if opens_tag(&src, at, name) { line } else { 0 };
                match index.get(name) {
                    Some(&i) if tags[i].1 == 0 => tags[i].1 = first,
                    Some(_) => {}
                    None => {
                        index.insert(name, tags.len());
                        tags.push((name.to_string(), first));
                    }
                }
            }
            bare = tags
                .iter()
                .filter(|(name, first)| *first != 0 && written_bare(&src, name))
                .map(|(name, _)| name.clone())
                .collect();
        }
        SpanTags {
            tags,
            bare,
            src,
            destructured: RefCell::new(HashMap::new()),
        }
    }
}
