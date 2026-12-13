//! `cargo_members`: the workspace members from the crate map, longest directory first (fork `cargoMembers`).

use super::CargoMember;
use std::cmp::Reverse;

/// One member per directory, from `(crate or package name, member directory)` entries. A key may be the package
/// spelling (`a-b`), its underscore form (`a_b`) or the `[lib]` name; each is normalized to the underscore form. When a
/// directory has more than one entry, a later name replaces the earlier and the directory keeps its first place.
/// Sorted stably by directory length in UTF-16 units (the fork's `length`), longest first, so the first member whose
/// directory prefixes a path is that file's crate.
pub(crate) fn cargo_members(map: &[(String, String)]) -> Vec<CargoMember> {
    let mut members: Vec<CargoMember> = Vec::new();
    for (alias, member) in map {
        let mut dir = member.as_str();
        while let Some(rest) = dir.strip_prefix("./") {
            dir = rest;
        }
        let dir = if dir == "." { "" } else { dir };
        let name = alias.replace('-', "_");
        match members.iter_mut().find(|m| m.dir == dir) {
            Some(existing) => existing.name = name,
            None => members.push(CargoMember { dir: dir.to_string(), name }),
        }
    }
    members.sort_by_key(|m| Reverse(m.dir.encode_utf16().count()));
    members
}
