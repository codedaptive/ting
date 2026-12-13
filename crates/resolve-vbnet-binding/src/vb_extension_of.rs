//! `vb_extension_of`: a VB.NET method's extension-method declaration.

use std::collections::HashSet;
use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node, NodeKind};
use regex::Regex;

use crate::vb_code_window::vb_code_window;
use crate::vb_extension::VbExtension;
use resolve_vbnet_types::{read_vb_type, split_vb_args, vb_close_paren};

/// The attribute blocks, then modifiers, ending the text before a declaration; group 1 the attribute blocks.
static ATTRIBUTES: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)((?:<[^<>]*>\s*)+)(?:(?:Public|Friend|Private|Protected|Shared|Overloads|Async|Iterator)\s+)*$")
        .ok()
});
static EXTENSION: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)\bExtension(?:Attribute)?\b").ok());
static OF_LIST: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)^\s*\(\s*Of\b").ok());
/// A type parameter's name (group 1), after `Of` and a variance keyword.
static TYPE_PARAM: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:Of\s+)?(?:In\s+|Out\s+)?([A-Za-z_][A-Za-z0-9_]*)").ok());
static OPEN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*\(").ok());
static ATTRIBUTE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"<[^<>]*>").ok());
static AS: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)\bAs\s+").ok());

/// A VB.NET method's extension-method declaration, `<Extension> Function F(s As String, …)` (fork `extensionOf` and
/// `readExtension`, vbnet-receivers.ts:1202-1247), read from its code lines from the one above its start through
/// six after it, joined: its `Function` or `Sub` head preceded by attribute blocks naming `Extension` (modifiers
/// between allowed), and its first parameter's `As` type, attributes dropped. `param` is `None` when that type is one
/// of the method's own `(Of …)` type parameters and not an array. `None` for another node, no such head or attribute,
/// an unclosed `(Of …)` list, or a first parameter with no type.
pub fn vb_extension_of(n: &Node, ctx: &dyn ResolutionContext) -> Option<VbExtension> {
    if n.kind != NodeKind::Method || n.language != Language::Vbnet {
        return None;
    }
    let start = n.start_line.saturating_sub(2) as usize;
    let code = vb_code_window(&n.file_path, start, n.start_line as usize + 6, ctx);
    let decl = Regex::new(&format!(r"(?i)\b(?:Function|Sub)\s+{}\b", regex::escape(&n.name))).ok()?.find(&code)?;
    let attributes = ATTRIBUTES.as_ref()?.captures(&code[..decl.start()])?;
    if !EXTENSION.as_ref()?.is_match(attributes.get(1)?.as_str()) {
        return None;
    }
    let mut at = decl.end();
    let mut type_params = HashSet::new();
    if OF_LIST.as_ref()?.is_match(&code[at..]) {
        let open = at + code[at..].find('(')?;
        let tp = TYPE_PARAM.as_ref()?;
        for p in split_vb_args(&code, open).unwrap_or_default() {
            if let Some(name) = tp.captures(&p).and_then(|c| c.get(1)) {
                type_params.insert(name.as_str().to_lowercase());
            }
        }
        at = vb_close_paren(&code, open)? + 1;
    }
    let open = OPEN.as_ref()?.find(&code[at..])?;
    let first = split_vb_args(&code, at + open.end() - 1)?.into_iter().next()?;
    let first = ATTRIBUTE.as_ref()?.replace_all(&first, "");
    let t = read_vb_type(&first, AS.as_ref()?.find(&first)?.end())?;
    let param = (t.array || !type_params.contains(&t.name.to_lowercase())).then_some(t);
    Some(VbExtension { node: n.clone(), param })
}
