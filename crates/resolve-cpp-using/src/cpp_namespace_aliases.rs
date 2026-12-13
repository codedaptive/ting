//! `cpp_namespace_aliases`: the namespace aliases a project's C and C++ files write.

use std::collections::HashMap;
use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use regex::Regex;

/// The file extensions read for aliases, case-insensitive (fork `cppNamespaceAliases`, cpp-namespaces.ts:30).
const EXTENSIONS: [&str; 9] = ["h", "hh", "hpp", "hxx", "inl", "c", "cc", "cpp", "cxx"];

/// The fork's alias pattern, cpp-namespaces.ts:33: a line that starts with `namespace X = a::b;`, spaces and tabs
/// only, and `\w` ASCII. It is matched a line at a time: it cannot cross a line, and the fork anchors it at a line's
/// start (`^` under `m`, after `\n`, `\r`, U+2028 or U+2029).
static ALIAS: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^[ \t]*namespace[ \t]+([A-Za-z_][A-Za-z0-9_]*)[ \t]*=[ \t]*(?:::)?([A-Za-z_][A-Za-z0-9_:]*)[ \t]*;")
        .ok()
});

fn is_cpp_file(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, ext)| EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

/// Every namespace alias the project's C and C++ files write, alias to the path it names without a leading `::`,
/// the first file's (in the index's file order) where several write one alias (fork `cppNamespaceAliases`,
/// cpp-namespaces.ts:25-40). Comments are not set aside, as the fork does not.
pub(crate) fn cpp_namespace_aliases(ctx: &dyn ResolutionContext) -> HashMap<String, String> {
    let mut aliases = HashMap::new();
    let Some(alias) = ALIAS.as_ref() else {
        return aliases;
    };
    for file in ctx.get_all_files().iter().filter(|f| is_cpp_file(f)) {
        let Some(source) = ctx.read_file(file).filter(|s| s.contains("namespace")) else {
            continue;
        };
        for line in source.split(['\n', '\r', '\u{2028}', '\u{2029}']) {
            if let Some(m) = alias.captures(line) {
                aliases.entry(m[1].to_owned()).or_insert_with(|| m[2].to_owned());
            }
        }
    }
    aliases
}
