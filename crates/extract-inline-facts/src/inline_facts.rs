//! `inline_facts`: the reasons (1 to 4 and 6) that apply to one Rust or Python function, and its body and parameters
//! when reason 6 does not (SPEC rule 64).

use super::body_statements::body_statements;
use super::captures_applies::captures_applies;
use super::defer_applies::defer_applies;
use super::find_function::find_function;
use super::inline_params::inline_params;
use super::multi_return_applies::multi_return_applies;
use super::spawn_applies::spawn_applies;
use super::statement_text::statement_text;
use super::{FunctionPosition, InlineBody, InlineFactsAnswer, InlineReason};
use extract_xiu::xiu_tree;
use ::shared_model::Language;

/// The inline facts of the function in `content` that starts at `function` (SPEC rule 64): every reason of 1 to 4
/// and 6 that applies, in the contract's order, and the body and parameters when reason 6 does not apply: when the
/// body is one statement and that statement is an expression. A function with no body (a Rust trait method
/// declaration) answers reason 1 when it applies and `NotSingleStatement`, with no body: reasons 2 to 4 read the body.
/// Reason 5 is not read here. `NoFunction` when no function starts there, `Unsupported` for a language other than
/// Rust or Python.
pub fn inline_facts(content: &str, language: Language, function: FunctionPosition) -> InlineFactsAnswer {
    let Some(tree) = xiu_tree(content, language) else {
        return InlineFactsAnswer::Unsupported;
    };
    let Some((node, body)) = find_function(&tree, content, language, function) else {
        return InlineFactsAnswer::NoFunction;
    };
    let Some(body) = body else {
        let defer = defer_applies(node, None, content, language).then_some(InlineReason::Defer);
        return InlineFactsAnswer::Facts {
            reasons: defer.into_iter().chain([InlineReason::NotSingleStatement]).collect(),
            body: None,
        };
    };
    let statements = body_statements(body);
    let text = match statements.as_slice() {
        [statement] => statement_text(*statement, content),
        _ => None,
    };
    let checks = [
        (InlineReason::Defer, defer_applies(node, Some(body), content, language)),
        (InlineReason::Spawn, spawn_applies(body, content, language)),
        (InlineReason::Captures, captures_applies(node, body, content, language)),
        (InlineReason::MultiReturn, multi_return_applies(body, &statements, language)),
        (InlineReason::NotSingleStatement, text.is_none()),
    ];
    let body = text.map(|body| InlineBody { body, params: inline_params(node, content) });
    InlineFactsAnswer::Facts {
        reasons: checks.into_iter().filter_map(|(reason, applies)| applies.then_some(reason)).collect(),
        body,
    }
}
