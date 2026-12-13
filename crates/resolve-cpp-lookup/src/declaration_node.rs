//! `declaration_node`: the declaration a C or C++ type name found by lookup stands for.

use crate::cpp_lookup::CppLookup;
use crate::pick::pick;
use shared_model::{Node, NodeKind};

/// `nodes` without their aliases, or `nodes` when all are aliases.
fn definitions_first<'a>(nodes: &[&'a Node]) -> Vec<&'a Node> {
    let defined: Vec<&Node> = nodes.iter().copied().filter(|n| n.kind != NodeKind::TypeAlias).collect();
    if defined.is_empty() {
        nodes.to_vec()
    } else {
        defined
    }
}

/// The one of `all` (every C/C++ type declared under one qualified name) that code at `lookup`'s site means (fork
/// `declarationNode`, cpp-supertypes.ts:398-415); None only when `all` is empty or none of several is visible. Of the
/// declarations seen (`lookup.visible`), the nearest one above the line in the site's file is the one in force (the
/// `#if` arms of one type, a template's specializations); else any in that file; else those in headers the file
/// includes; else every one seen. Among them a definition beats an alias of its name, and `pick` chooses by where
/// each is written. An alias stands for the definition of its name in a file that includes the alias's own, when
/// there is one: redis's `typedef struct dictEntry dictEntry;` in src/dict.h is the struct in src/dict.c.
pub(crate) fn declaration_node(all: &[Node], lookup: &CppLookup) -> Option<Node> {
    if all.len() <= 1 {
        return all.first().cloned();
    }
    let includers = |file: &str| lookup.includers.includers(file, lookup.ctx, lookup.imports);
    let seen: Vec<&Node> = all.iter().filter(|n| (lookup.visible)(n)).collect();
    let own: Vec<&Node> = seen.iter().copied().filter(|n| n.file_path == lookup.file).collect();
    let nearest_above = own
        .iter()
        .copied()
        .filter(|n| n.start_line <= lookup.line)
        .min_by_key(|n| std::cmp::Reverse(n.start_line));
    let included: Vec<&Node> = match nearest_above {
        Some(n) => vec![n],
        None if !own.is_empty() => own,
        None => seen.iter().copied().filter(|n| includers(&n.file_path).contains(lookup.file)).collect(),
    };
    let near = if included.is_empty() { &seen } else { &included };
    let found = pick(&definitions_first(near), lookup.file)?;
    if found.kind != NodeKind::TypeAlias {
        return Some(found.clone());
    }
    let alias_includers = includers(&found.file_path);
    let homes: Vec<&Node> = all
        .iter()
        .filter(|n| n.kind != NodeKind::TypeAlias && alias_includers.contains(&n.file_path))
        .collect();
    Some(pick(&homes, &found.file_path).unwrap_or(found).clone())
}
