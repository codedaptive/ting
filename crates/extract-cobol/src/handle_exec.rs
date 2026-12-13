//! cobol.ts:137-169 `handleExec`: the statically resolvable shapes inside an opaque `EXEC ... END-EXEC` block.

use super::{cobol_ref, collapse, deref_same_file_value, js_view_of};
use ::extract_base::tree_sitter::{ExtractorContext, NodeExtra};
use ::regex::bytes::Regex;
use ::shared::{EdgeKind, NodeKind};
use ::source_files::js::js_regex;
use std::sync::LazyLock;
use ::tree_sitter::Node;

/// EXEC CICS LINK/XCTL: the program target, a quoted literal (group 1) or a data name (group 2).
static CICS_PROGRAM: LazyLock<Option<Regex>> = LazyLock::new(|| {
    js_regex(
        r#"(?i)\b(?:LINK|XCTL)\b[\s\S]*?\bPROGRAM\s*\(\s*(?:['"]([A-Za-z0-9$#@-]+)['"]|([A-Za-z0-9-]+))\s*\)"#,
        "",
    )
});
/// EXEC CICS RETURN/START: the next transaction, a quoted literal (group 1) or a data name (group 2).
static CICS_TRANSID: LazyLock<Option<Regex>> = LazyLock::new(|| {
    js_regex(
        r#"(?i)\b(?:RETURN|START)\b[\s\S]*?\bTRANSID\s*\(\s*(?:['"]([A-Za-z0-9$#@]{1,4})['"]|([A-Za-z0-9-]+))\s*\)"#,
        "",
    )
});
/// EXEC SQL INCLUDE <member>: the SQL form of COPY.
static SQL_INCLUDE: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r"(?i)\bSQL\b[\s\S]*?\bINCLUDE\s+([A-Za-z0-9$#@-]+)", ""));

/// A CICS LINK/XCTL program as a `calls` reference; a RETURN/START TRANSID of one to four characters as a
/// `calls` reference to `cics-transid:<TRANSID>` (the CICS resolver maps it to the program that owns the
/// transaction); both from `from`, a data name read through `deref_same_file_value`, and a name that does not
/// deref skipped. An SQL INCLUDE as an import node in the current scope and an `imports` reference from `from`.
pub(crate) fn handle_exec(node: Node, ctx: &mut ExtractorContext, from: &str) {
    let source = ctx.walk_source();
    let text = source.node_text(node);
    let view = js_view_of(text);
    if let Some(program) = target(&CICS_PROGRAM, &view, ctx) {
        cobol_ref(ctx, from, &program, EdgeKind::Calls, node);
    }
    if let Some(transid) = target(&CICS_TRANSID, &view, ctx).filter(|tx| is_transid(tx)) {
        let name = format!("cics-transid:{}", transid.to_ascii_uppercase());
        cobol_ref(ctx, from, &name, EdgeKind::Calls, node);
    }
    let member = SQL_INCLUDE.as_ref().and_then(|re| re.captures(&view)).and_then(|caps| caps.get(1));
    if let Some(member) = member {
        let member = String::from_utf8_lossy(member.as_bytes()).into_owned();
        let extra = NodeExtra {
            signature: Some(collapse(text)),
            ..NodeExtra::default()
        };
        ctx.create_node(NodeKind::Import, &member, node, extra);
        cobol_ref(ctx, from, &member, EdgeKind::Imports, node);
    }
}

/// The literal in group 1, else group 2's data name dereferenced.
fn target(re: &LazyLock<Option<Regex>>, view: &[u8], ctx: &ExtractorContext) -> Option<String> {
    let caps = re.as_ref()?.captures(view)?;
    if let Some(literal) = caps.get(1) {
        return Some(String::from_utf8_lossy(literal.as_bytes()).into_owned());
    }
    deref_same_file_value(&String::from_utf8_lossy(caps.get(2)?.as_bytes()), ctx)
}

/// cobol.ts:158 `/^[A-Za-z0-9$#@]{1,4}$/`: a CICS transaction ID.
fn is_transid(text: &str) -> bool {
    (1..=4).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_alphanumeric() || b"$#@".contains(&b))
}
