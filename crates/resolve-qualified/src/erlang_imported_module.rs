//! `erlang_imported_module`: the module an Erlang file imports a function from.

use ::regex::Regex;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use std::sync::LazyLock;

/// A line-anchored `-import(Mod, [f/1, g/2]).`, the module optionally quoted. `\w` is spelled out as ASCII, as the
/// fork's JavaScript reads it.
static IMPORT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?m)^-import\(\s*'?([A-Za-z_][A-Za-z0-9_@]*)'?\s*,\s*\[([^\]]*)\]\s*\)\s*\.").ok()
});

/// The module the reference's file `-import`s `name/arity` from (fork name-matcher.ts:33020-33029): the first import
/// whose list holds the function, name optionally quoted and spaces allowed around the `/`. `None` when the file
/// cannot be read, has no `-import`, or no import lists the function at that arity (`f/1` is not `f/11`).
pub(crate) fn erlang_imported_module(
    name: &str,
    arity: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let source = ctx.read_file(&r.file_path)?;
    if !source.contains("-import") {
        return None;
    }
    // The fork's trailing `\b` after the arity's digits: the next character is not an ASCII word character.
    let listed = cached_regex(&format!(
        r"(?:^|[\s,])'?{}'?\s*/\s*{}(?:[^A-Za-z0-9_]|$)",
        ::regex::escape(name),
        ::regex::escape(arity)
    ))?;
    IMPORT
        .as_ref()?
        .captures_iter(&source)
        .find(|import| listed.is_match(&import[2]))
        .map(|import| import[1].to_string())
}
