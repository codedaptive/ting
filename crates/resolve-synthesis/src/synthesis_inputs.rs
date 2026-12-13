//! `synthesis_inputs`: the indexed files synthesis reads (fork 4fdda779, callback-synthesizer.ts:5622-5638).

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::has_synthesis_pattern::has_synthesis_pattern;
use resolve_jsx_candidates::has_markup;
use resolve_jsx_files::imported_tag_modules;
use resolve_react_components::lazy_value_modules;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::project_config::ProjectConfig;

/// A file whose tags the JSX pass reads: a script, or a single-file component's (fork `JSX_INPUT_FILE`, :2045).
static JSX_INPUT_FILE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"\.(?:[cm]?[jt]sx?|vue|svelte|astro)$"));

/// Each file of `ctx.get_all_files()` that reads and passes `has_synthesis_pattern`, and after each the files the
/// JSX pass reads for it (fork `collectInputs`): the modules its lazy values load, with the barrels passed, when it
/// writes `import(` (`lazy_value_modules`), and, for a JSX input file with markup, the files its project-imported
/// tags are read through (`imported_tag_modules`). In first-appearance order, each once. Unlike the fork, every
/// added module must be one the index holds: the store's `synthesis_inputs.file_path` references `files(path)`
/// (crates/store/src/schema/synthesis_inputs_migration.rs), so a readable file outside the index is left out. One
/// project config serves the whole call, so its aliases and workspaces are read once per call, not once per file (the
/// jsx-render pass, `jsx_child_edges`, builds its own).
pub fn synthesis_inputs(ctx: &dyn ResolutionContext) -> Vec<String> {
    let cfg = ProjectConfig::default();
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    let mut add = |file: String| {
        if seen.insert(file.clone()) {
            found.push(file);
        }
    };
    for file in ctx.get_all_files() {
        let Some(content) = ctx.read_file(&file) else {
            continue;
        };
        if !has_synthesis_pattern(&file, &content) {
            continue;
        }
        let mut reads = Vec::new();
        if writes_dynamic_import(&content) {
            reads.extend(lazy_value_modules(&file, ctx, &cfg));
        }
        if is_jsx_input_file(&file) && has_markup(&content) {
            reads.extend(imported_tag_modules(ctx, &cfg, &file, &content));
        }
        add(file);
        reads
            .into_iter()
            .filter(|read| ctx.is_indexed_file(read))
            .for_each(&mut add);
    }
    found
}

/// `/\bimport\s*\(/` (fork :5631).
fn writes_dynamic_import(content: &str) -> bool {
    static IMPORT_CALL: LazyLock<Result<Regex, regex::Error>> =
        LazyLock::new(|| Regex::new(r"\bimport\s*\("));
    IMPORT_CALL.as_ref().is_ok_and(|re| re.is_match(content))
}

fn is_jsx_input_file(file: &str) -> bool {
    JSX_INPUT_FILE.as_ref().is_ok_and(|re| re.is_match(file))
}
