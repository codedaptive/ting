//! `lua_require_file`: the file node a Lua or Luau `require` loads (fork `resolveLuaRequire`,
//! import-resolver.ts:3847-3886, called for Lua requires at :3370-3377).

/// The file node (`file_node` of the project file) the module `name` of a `require` written in `from_file` loads,
/// among the project's `files`; `None` when no file answers. `name` is a dotted module path (`telescope.config` from
/// `require("telescope.config")` names `telescope/config.lua`) or a Roblox instance-path leaf (`Signal` from
/// `require(script.Parent.Signal)`). The candidates are `<path>.lua`, `<path>.luau`, `<path>/init.lua` and
/// `<path>/init.luau`, in that order, each matched by path suffix at a `/` boundary (case-sensitive), since the module
/// root (`lua/`, `src/`, ...) is project-specific. Among one candidate's matches the file sharing the longest leading
/// prefix with `from_file` wins, ties kept in `files` order: an instance-path require resolves within the requiring
/// file's own package. A best match that is `from_file` itself, or that has no file node, is passed over for the next
/// candidate, so `x.lua` requiring `x` reaches `x/init.lua`.
pub fn lua_require_file<T>(
    name: &str,
    from_file: &str,
    files: &[String],
    file_node: impl Fn(&str) -> Option<T>,
) -> Option<T> {
    if name.is_empty() {
        return None;
    }
    let base = name.replace('.', "/");
    [".lua", ".luau", "/init.lua", "/init.luau"]
        .iter()
        .map(|ending| format!("{base}{ending}"))
        .find_map(|suffix| best_match(&suffix, from_file, files).and_then(|file| file_node(file)))
}

/// The file of `files` equal to `suffix` or ending in `/<suffix>` that shares the longest leading prefix with
/// `from_file` (the first such in `files` order), unless that file is `from_file`.
fn best_match<'a>(suffix: &str, from_file: &str, files: &'a [String]) -> Option<&'a str> {
    let mut best: Option<(&String, usize)> = None;
    for file in files {
        let matches = file
            .strip_suffix(suffix)
            .is_some_and(|head| head.is_empty() || head.ends_with('/'));
        if !matches {
            continue;
        }
        let shared = shared_prefix_len(file, from_file);
        if best.is_none_or(|(_, longest)| shared > longest) {
            best = Some((file, shared));
        }
    }
    best.map(|(file, _)| file.as_str()).filter(|file| *file != from_file)
}

/// How many leading characters `a` and `b` have in common.
fn shared_prefix_len(a: &str, b: &str) -> usize {
    a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count()
}
