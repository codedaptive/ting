//! `vb_bcl_instance_methods`: the instance methods of .NET's everyday types.

use resolve_vbnet_types::{VbType, vb_type_key};

// Each list ends with `Object`'s instance methods, which every type has (fork `OBJECT_METHODS`,
// vbnet-receivers.ts:1249-1250).
const STRING: &[&str] = &[
    "clone", "compareto", "contains", "copyto", "endswith", "getenumerator", "gettypecode", "indexof", "indexofany",
    "insert", "isnormalized", "lastindexof", "lastindexofany", "normalize", "padleft", "padright", "remove", "replace",
    "split", "startswith", "substring", "tochararray", "tolower", "tolowerinvariant", "toupper", "toupperinvariant",
    "trim", "trimend", "trimstart", "tostring", "equals", "gethashcode", "gettype",
];
const STRING_BUILDER: &[&str] = &[
    "append", "appendformat", "appendjoin", "appendline", "clear", "copyto", "ensurecapacity", "getchunks", "insert",
    "remove", "replace", "tostring", "equals", "gethashcode", "gettype",
];
const LIST: &[&str] = &[
    "add", "addrange", "asreadonly", "binarysearch", "clear", "contains", "convertall", "copyto", "exists", "find",
    "findall", "findindex", "findlast", "findlastindex", "foreach", "getenumerator", "getrange", "indexof", "insert",
    "insertrange", "lastindexof", "remove", "removeall", "removeat", "removerange", "reverse", "sort", "toarray",
    "trimexcess", "trueforall", "tostring", "equals", "gethashcode", "gettype",
];
const DICTIONARY: &[&str] = &[
    "add", "clear", "containskey", "containsvalue", "ensurecapacity", "getenumerator", "remove", "trimexcess", "tryadd",
    "trygetvalue", "tostring", "equals", "gethashcode", "gettype",
];
const HASH_SET: &[&str] = &[
    "add", "clear", "contains", "copyto", "exceptwith", "getenumerator", "intersectwith", "ispropersubsetof",
    "ispropersupersetof", "issubsetof", "issupersetof", "overlaps", "remove", "removewhere", "setequals",
    "symmetricexceptwith", "trimexcess", "trygetvalue", "unionwith", "tostring", "equals", "gethashcode", "gettype",
];
const ARRAY: &[&str] = &[
    "clone", "copyto", "getenumerator", "getlength", "getlonglength", "getlowerbound", "getupperbound", "getvalue",
    "initialize", "setvalue", "tostring", "equals", "gethashcode", "gettype",
];

/// The lowercased instance methods of a .NET type the fork's table knows, `Object`'s included: `String`,
/// `StringBuilder`, `List`, `Dictionary`, `HashSet` by `vb_type_key`, and any array (fork `BCL_INSTANCE_METHODS` and
/// `bclInstanceMethods`, vbnet-receivers.ts:1252-1280). `None` for any other type.
pub fn vb_bcl_instance_methods(t: &VbType) -> Option<&'static [&'static str]> {
    if t.array {
        return Some(ARRAY);
    }
    match vb_type_key(t).as_str() {
        "string" => Some(STRING),
        "stringbuilder" => Some(STRING_BUILDER),
        "list" => Some(LIST),
        "dictionary" => Some(DICTIONARY),
        "hashset" => Some(HASH_SET),
        _ => None,
    }
}
