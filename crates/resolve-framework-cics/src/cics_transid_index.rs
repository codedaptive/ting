//! The transaction id -> owning program module map (fork cics.ts:34-54 `buildIndex`).

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Language, Node, NodeKind};
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

/// A data item's `VALUE 'XXXX'` clause (cics.ts:25); the fork's `\b` is ASCII, as `(?-u:\b)` is here.
static VALUE_LITERAL: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"(?i-u:\bVALUE)\s+['"]([A-Za-z0-9$#@]{1,4})['"]"#));

/// The fork's data-node order: every variable, then every field, then every constant (cics.ts:36-40).
const DATA_KINDS: [NodeKind; 3] = [NodeKind::Variable, NodeKind::Field, NodeKind::Constant];

/// Each transaction id a COBOL data item named `*TRAN*` declares by `VALUE`, mapped to the first COBOL module of
/// that item's file. The first declaration in a file with a COBOL module wins; one in a file with no module (a
/// copybook) maps nothing and leaves the id to a later declaration. Built
/// lazily, only when a `cics-transid:` reference reaches resolve on a COBOL project; it then reads every indexed
/// file's nodes once and puts the data items in the fork's order: by kind as `DATA_KINDS` lists them, then by file
/// path, start line and id (queries.ts:1708).
pub(crate) fn cics_transid_index(ctx: &dyn ResolutionContext) -> HashMap<String, String> {
    let mut modules: HashMap<String, String> = HashMap::new();
    let mut data: Vec<(usize, Node)> = Vec::new();
    for file in ctx.get_all_files() {
        let nodes = ctx.get_nodes_in_file(&file);
        // getNodesByFile orders by start line, then id (queries.ts:1417).
        let module = nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Module && n.language == Language::Cobol)
            .min_by(|a, b| (a.start_line, &a.id).cmp(&(b.start_line, &b.id)));
        if let Some(module) = module {
            modules.insert(file.clone(), module.id.clone());
        }
        data.extend(nodes.into_iter().filter_map(|n| {
            let rank = DATA_KINDS.iter().position(|&k| k == n.kind)?;
            (n.language == Language::Cobol).then_some((rank, n))
        }));
    }
    data.sort_by(|(ra, a), (rb, b)| {
        (ra, &a.file_path, a.start_line, &a.id).cmp(&(rb, &b.file_path, b.start_line, &b.id))
    });
    let mut index = HashMap::new();
    let Ok(value_literal) = VALUE_LITERAL.as_ref() else {
        return index;
    };
    for (_, node) in data {
        // `/TRAN/i` without the `u` flag folds ASCII only.
        if !node.name.to_ascii_uppercase().contains("TRAN") {
            continue;
        }
        let Some(tx) = node
            .signature
            .as_deref()
            .and_then(|s| value_literal.captures(s))
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_ascii_uppercase())
        else {
            continue;
        };
        if index.contains_key(&tx) {
            continue;
        }
        if let Some(module) = modules.get(&node.file_path) {
            index.insert(tx, module.clone());
        }
    }
    index
}
