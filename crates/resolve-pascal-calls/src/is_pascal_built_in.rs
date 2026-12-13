//! `is_pascal_built_in`: whether a Pascal name is a built-in or a standard unit's name.

/// The RTL's unit namespaces as it spells them (fork index.ts:185-189); spelled otherwise, a receiver is most likely
/// a variable that hides one, so only `system.` also matches in any case.
const PASCAL_UNIT_PREFIXES: [&str; 15] = [
    "System.", "Winapi.", "Vcl.", "Fmx.", "Data.", "Datasnap.", "Soap.", "Xml.", "Web.", "REST.", "FireDAC.", "IBX.",
    "IdHTTP", "IdTCP", "IdSSL",
];

/// The fork's `PASCAL_BUILT_INS` (index.ts:192-210), lowercased, in its order: Pascal names ignore case.
const PASCAL_BUILT_INS: [&str; 87] = [
    "system", "sysutils", "classes", "types", "variants", "strutils", "math", "dateutils", "ioutils",
    "generics.collections", "generics.defaults", "rtti", "typinfo", "syncobjs", "regularexpressions", "sysinit",
    "windows", "messages", "graphics", "controls", "forms", "dialogs", "stdctrls", "extctrls", "comctrls", "menus",
    "actnlist", "writeln", "write", "readln", "read", "inc", "dec", "ord", "chr", "length", "setlength", "high", "low",
    "assigned", "freeandnil", "format", "inttostr", "strtoint", "floattostr", "strtofloat", "trim", "uppercase",
    "lowercase", "pos", "copy", "delete", "insert", "now", "date", "time", "datetostr", "strtodate", "raise", "exit",
    "break", "continue", "abort", "true", "false", "nil", "self", "result", "create", "destroy", "free", "tobject",
    "tcomponent", "tpersistent", "tinterfacedobject", "tlist", "tstringlist", "tstrings", "tstream", "tmemorystream",
    "tfilestream", "exception", "eabort", "econverterror", "eaccessviolation", "iinterface", "iunknown",
];

/// Whether the fork's `isBuiltInOrExternal` takes this name as Pascal's (index.ts:3852-3862): it starts with a unit
/// prefix as spelled or with `system.` in any case, or its lowercase is a built-in.
pub(crate) fn is_pascal_built_in(name: &str) -> bool {
    let lower = name.to_lowercase();
    PASCAL_UNIT_PREFIXES.iter().any(|p| name.starts_with(p))
        || lower.starts_with("system.")
        || PASCAL_BUILT_INS.contains(&lower.as_str())
}
