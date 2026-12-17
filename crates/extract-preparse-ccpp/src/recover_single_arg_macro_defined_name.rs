//! A single-argument macro definition (`NATIVE_FN(name) { … }`) is named after its argument only when a preceding
//! local `#define` uses its sole parameter as the function declarator (c-cpp.ts `recoverSingleArgMacroDefinedName`
//! at 4fdda779). Enclosing scopes are walked, but never across conditional compilation or an `#undef`.

use shared_text::trim_js_whitespace as js_trimmed;
use ::tree_sitter::Node;
use regex::Regex;
use std::sync::LazyLock;
use extract_base_positions::WalkSource;

static DECLARATOR_REPLACEMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:[A-Za-z_][A-Za-z0-9_:]*\s+)+[*&\s]*([A-Za-z_][A-Za-z0-9_]*)\s*\([^(){};#]*\)\s*$")
        .unwrap_or_else(|err| panic!("invalid macro replacement regex: {err}"))
});
static TYPEDEF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)typedef(?-u:\b)").unwrap_or_else(|err| panic!("invalid typedef regex: {err}")));
static LINE_CONTINUATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\\r?\n").unwrap_or_else(|err| panic!("invalid continuation regex: {err}")));

pub(super) fn recover_single_arg_macro_defined_name(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if node.kind() != "function_definition" {
        return None;
    }
    let (macro_node, argument) = macro_and_argument(node)?;
    let macro_name = source.node_text(macro_node);
    let text = |n: Node| source.node_text(n);
    let mut scope = Some(node);
    while let Some(current) = scope {
        if current.kind() == "preproc_else" || current.kind().starts_with("preproc_elif") {
            return None;
        }
        let mut prev = current.prev_named_sibling();
        while let Some(p) = prev {
            prev = p.prev_named_sibling();
            if p.kind().starts_with("preproc_if") {
                return None;
            }
            if p.kind() == "preproc_call"
                && p.child_by_field_name("directive").map(text) == Some("#undef")
                && p.child_by_field_name("argument").map(|a| js_trimmed(text(a))) == Some(macro_name)
            {
                return None;
            }
            if !matches!(p.kind(), "preproc_function_def" | "preproc_def")
                || p.child_by_field_name("name").map(text) != Some(macro_name)
            {
                continue;
            }
            return declares_its_parameter(p, source).then(|| text(argument).to_string());
        }
        scope = current.parent();
    }
    None
}

/// The nearest `#define` of the macro takes one parameter and expands to a declarator named by it, no typedef.
fn declares_its_parameter(define: Node, source: &WalkSource<'_>) -> bool {
    let params = define.child_by_field_name("parameters");
    let param = params.and_then(|ps| ps.named_child(0));
    let value = define.child_by_field_name("value");
    let (Some(1), Some(param), Some(value)) = (params.map(|ps| ps.named_child_count()), param, value) else {
        return false;
    };
    if param.kind() != "identifier" {
        return false;
    }
    let replacement = LINE_CONTINUATION.replace_all(source.node_text(value), " ");
    let replacement = js_trimmed(&replacement);
    let declared = DECLARATOR_REPLACEMENT.captures(replacement).and_then(|m| m.get(1));
    !TYPEDEF.is_match(replacement) && declared.map(|m| m.as_str()) == Some(source.node_text(param))
}

/// C parses `NATIVE_FN(name)` as return type `NATIVE_FN` and a parenthesized `(name)` declarator; C++ as an
/// implicit-return-type function whose one parameter is the bare name.
fn macro_and_argument(node: Node) -> Option<(Node, Node)> {
    let declarator = node.child_by_field_name("declarator")?;
    if declarator.kind() == "parenthesized_declarator" && declarator.named_child_count() == 1 {
        let macro_node = node.child_by_field_name("type")?;
        let argument = declarator.named_child(0)?;
        return (macro_node.kind() == "type_identifier" && argument.kind() == "identifier")
            .then_some((macro_node, argument));
    }
    if declarator.kind() != "function_declarator" || node.child_by_field_name("type").is_some() {
        return None;
    }
    let macro_node = declarator.child_by_field_name("declarator")?;
    let params = declarator.child_by_field_name("parameters")?;
    let param = params.named_child(0)?;
    if macro_node.kind() != "identifier"
        || params.named_child_count() != 1
        || param.kind() != "parameter_declaration"
        || param.named_child_count() != 1
    {
        return None;
    }
    let argument = param.named_child(0)?;
    (argument.kind() == "type_identifier").then_some((macro_node, argument))
}
