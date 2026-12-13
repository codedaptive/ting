//! `superclasses_of`: the classes a TS/JS class `extends`.

use crate::extends_clause::extends_clause;
use crate::is_js_super_call_language::is_js_super_call_language;
use crate::js_words::js_words;
use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::ExportWant;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::source_text::rust_byte_column;
use ::resolve_base::types::ImportMapping;
use ::shared::Node;
use ::shared::NodeKind;
use std::collections::HashSet;

/// The lines a class header is read over: its first line and the 30 after it, as `header_of` reads one (fork
/// `typeHeader`, `name-matcher.ts:14435-14439`).
const HEADER_LINES: usize = 31;

/// What one word of an `extends` clause names: the node its import resolves to, or a class by name.
enum Wanted {
    Id(String),
    Name(String),
}

/// What the import `m` of `cls`'s file names: the node its module exports under it (`find_exported_symbol`, as
/// `resolve_via_import` asks, so a default import is its own module's default export whatever that class is called);
/// when its module or that export cannot be found in the project (a bare package), the name it is exported under, or
/// the local word for a default import.
fn imported(m: &ImportMapping, cls: &Node, ctx: &dyn ResolutionContext, imports: &JsImportResolver) -> Wanted {
    let want = ExportWant {
        is_default: m.is_default,
        is_namespace: false,
        exported_name: if m.is_default { "default".to_string() } else { m.exported_name.clone() },
        member_name: None,
    };
    imports
        .resolve_path(ctx, &m.source, &cls.file_path, cls.language)
        .and_then(|path| imports.find_exported_symbol(ctx, &path, &want, cls.language, &mut HashSet::new(), 0))
        .map_or_else(
            || Wanted::Name(if m.is_default { m.local_name.clone() } else { m.exported_name.clone() }),
            |node| Wanted::Id(node.id),
        )
}

/// The `extends` clause of `cls`'s own declaration (`extends_clause`), read from its start column on its first line
/// (UTF-16 units, through `rust_byte_column`) through at most the 30 lines after it and its last, so a class declared
/// after another on the same line reads its own header: each word that is a local name of one of the file's imports is
/// what that import names (`imported`), any other word a class by that name; `None` when its file, its first line or
/// its `class` keyword cannot be read.
fn own_extends_clause(cls: &Node, ctx: &dyn ResolutionContext, imports: &JsImportResolver) -> Option<Vec<Wanted>> {
    let lines = file_lines(ctx, &cls.file_path)?;
    let first = cls.start_line.saturating_sub(1) as usize;
    let end = lines.len().min(cls.end_line as usize).min(first + HEADER_LINES);
    let (head, rest) = lines.get(first..end)?.split_first()?;
    let decl = std::iter::once(&head[rust_byte_column(head, cls.start_column)..])
        .chain(rest.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join("\n");
    let clause = extends_clause(&decl)?;
    let mappings = imports.file_imports(ctx, &cls.file_path, cls.language);
    let wanted = js_words(&clause)
        .into_iter()
        .map(|(_, word)| match mappings.iter().find(|m| m.local_name == word) {
            Some(m) => imported(m, cls, ctx, imports),
            None => Wanted::Name(word.to_string()),
        })
        .collect();
    Some(wanted)
}

/// The classes of the super-call languages that `cls` `extends` (fork `superclassesOf` over `getSuperclassNodes`,
/// `js-super-calls.ts:125-127`, `resolution/index.ts:1160-1170`): of its resolved supertype nodes, those its own
/// header's `extends` clause names, an imported word by the node its import resolves to and any other word by name; so
/// a class it `implements` is none. When the header cannot be read, every class among them, since the supertype nodes
/// alone cannot tell `extends` from `implements`. `imports` resolves the file's imports, remembered across calls.
pub(crate) fn superclasses_of(cls: &Node, ctx: &dyn ResolutionContext, imports: &JsImportResolver) -> Vec<Node> {
    let extended = own_extends_clause(cls, ctx, imports);
    ctx.get_supertype_nodes(&cls.id)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Class && is_js_super_call_language(n.language))
        .filter(|n| {
            extended.as_ref().is_none_or(|words| {
                words.iter().any(|w| match w {
                    Wanted::Id(id) => *id == n.id,
                    Wanted::Name(name) => *name == n.name,
                })
            })
        })
        .collect()
}
