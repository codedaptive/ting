use extract_base_context::Walker as _;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use regex::Regex;
use std::sync::LazyLock;

/// `/^\s*(?:class\s+)?(?:procedure|function|constructor|destructor|operator)\s+$/i`, JavaScript's `\s`, ASCII folding.
static HEADER_PREFIX: LazyLock<Regex> = LazyLock::new(|| {
    let s = PASCAL_JS_SPACE;
    Regex::new(&format!(
        r"^{s}*(?:(?i-u:class){s}+)?(?i-u:procedure|function|constructor|destructor|operator){s}+$"
    ))
    .unwrap_or_else(|err| panic!("invalid Pascal header prefix regex: {err}"))
});

/// `TFoo.Bar` in `procedure TFoo.Bar;`, which a tree with errors may parse as a statement: on a tree with errors,
/// whether the node's line up to its column (in UTF-16 units) is a routine header's keywords. Never on a clean
/// tree.
pub(crate) fn is_pascal_header_name(ctx: &mut NativeWalker, node: Node) -> bool {
    if !pascal_tree_broken(ctx, node) {
        return false;
    }
    let row = ctx.layer.start_position(node).row;
    let column = usize::try_from(ctx.position(row, ctx.layer.start_byte(node)).1).unwrap_or(usize::MAX);
    let line = pascal_source_lines(ctx).get(row).map_or("", String::as_str);
    let units: Vec<u16> = line.encode_utf16().take(column).collect();
    HEADER_PREFIX.is_match(&String::from_utf16_lossy(&units))
}

/// `/^(\s*)(?:class\s+)?(?:procedure|function|constructor|destructor|operator)\s+([A-Za-z_]\w*(?:<[^>]*>)?(?:\.[A-Za-z_]\w*(?:<[^>]*>)?)*)/i`:
/// group 1 the header's indentation, group 2 its dotted name. JavaScript's `\s` and ASCII `\w`; the `i` flag folds
/// ASCII letters only (without `u`, `ſ` is no `s` and the Kelvin sign no `k`).
pub(crate) static PASCAL_TEXT_HEADER: LazyLock<Regex> = LazyLock::new(|| {
    let s = PASCAL_JS_SPACE;
    let word = r"[A-Za-z_][A-Za-z0-9_]*(?:<[^>]*>)?";
    let keyword = "(?i-u:procedure|function|constructor|destructor|operator)";
    Regex::new(&format!(r"^({s}*)(?:(?i-u:class){s}+)?{keyword}{s}+({word}(?:\.{word})*)"))
        .unwrap_or_else(|err| panic!("invalid Pascal text header regex: {err}"))
});

/// `\s` in a JavaScript regex: the WhiteSpace and LineTerminator characters, with U+FEFF and without U+0085 (Rust's
/// `\s` is the other way round for both).
pub(crate) const PASCAL_JS_SPACE: &str =
    r"[\t\n\x0B\x0C\r \x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]";

/// The declared type of a local written as a routine type (`procedure of object`, `reference to function: Integer`),
/// which no class stands for: a method given to it is a method pointer.
pub(crate) const PASCAL_ROUTINE_TYPE: &str = "procedure";

/// The root's `has_error`, reached from `node` up its parents at the first ask and kept for the file.
pub(crate) fn pascal_tree_broken(ctx: &mut NativeWalker, node: Node) -> bool {
    *ctx.pascal.tree_broken.get_or_insert_with(|| {
        let mut root = node;
        while let Some(parent) = root.parent() {
            root = parent;
        }
        root.has_error()
    })
}

/// The parsed source split at each `\n`, a `\r` before it dropped, made at the first ask and kept for the file.
pub(crate) fn pascal_source_lines<'c>(ctx: &'c mut NativeWalker<'_>) -> &'c [String] {
    let source = ctx.source;
    ctx.pascal.source_lines.get_or_insert_with(|| {
        source
            .split('\n')
            .map(|line| line.strip_suffix('\r').unwrap_or(line).to_string())
            .collect()
    })
}
