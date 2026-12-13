//! `external_requirements`: the external-conformance table (fork orphans.ts `EXTERNAL_REQUIREMENTS`,
//! `externalRequirements`).

/// The requirement names of a well-known type outside the index, for `language`, keyed by the type's last path
/// segment (generic arguments dropped), or `None` when the pair is not listed. A HEURISTIC: the index holds no node
/// for these types, so their requirements cannot be read; this curated list covers the common conformances whose
/// methods only the language runtime or a framework calls. A member of a type conforming to an unlisted external
/// type, or under an unlisted name, stays reported with the conformance named so the reader can judge.
pub fn external_requirements(language: &str, type_name: &str) -> Option<&'static [&'static str]> {
    match language {
        "swift" => swift(type_name),
        "rust" => rust(type_name),
        _ => None,
    }
}

fn swift(type_name: &str) -> Option<&'static [&'static str]> {
    Some(match type_name {
        "Hashable" => &["hash", "=="],
        "Equatable" => &["=="],
        "Comparable" => &["<"],
        "Encodable" => &["encode"],
        "Decodable" => &["init"],
        "Codable" => &["encode", "init"],
        "CustomStringConvertible" => &["description"],
        "Identifiable" => &["id"],
        // Error has no required members, so this entry excludes nothing; it records that Error was considered.
        "Error" => &[],
        _ => return None,
    })
}

fn rust(type_name: &str) -> Option<&'static [&'static str]> {
    Some(match type_name {
        "Display" | "Debug" => &["fmt"],
        "Default" => &["default"],
        "From" => &["from"],
        "TryFrom" => &["try_from"],
        "FromStr" => &["from_str"],
        "Drop" => &["drop"],
        "Iterator" => &["next"],
        "Clone" => &["clone"],
        "PartialEq" => &["eq", "ne"],
        "PartialOrd" => &["partial_cmp"],
        "Ord" => &["cmp"],
        "Hash" => &["hash"],
        "Deref" => &["deref"],
        "DerefMut" => &["deref_mut"],
        "AsRef" => &["as_ref"],
        "Future" => &["poll"],
        "Serialize" => &["serialize"],
        "Deserialize" => &["deserialize"],
        "Error" => &["source"],
        _ => return None,
    })
}
