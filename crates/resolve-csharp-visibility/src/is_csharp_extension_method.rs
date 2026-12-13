//! `is_csharp_extension_method`: whether a C# method is an extension method.

use resolve_csharp_scope::{csharp_declaration_source, csharp_past_attributes};
use resolve_name_memo::ExactNameMemo;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::Language;
use shared_model::Node;

/// Fork `CSHARP_THIS_PARAMETER` (name-matcher.ts:25822), anchored where the first parameter starts: `this T x`,
/// `ref this int x`.
const THIS_PARAMETER: &str = r"^(?:(?:ref|in|scoped|readonly)\s+)*this\s";

/// Fork `isCsharpExtensionMethod` (name-matcher.ts:25829-25843): whether `method` is a C# method whose first
/// parameter, past its attributes (`csharp_past_attributes`), is written `this T x`. The parameter list is the first
/// `name(` or `name<…>(` in the method's declaration source (`csharp_declaration_source`), found by the name since
/// attributes may stand above it, the return type may be a tuple and the list may wrap. The file is read through
/// `memo`.
pub fn is_csharp_extension_method(method: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    if method.language != Language::Csharp {
        return false;
    }
    let source = csharp_declaration_source(method, ctx, memo);
    let list = format!(r"(?-u:\b){}\s*(?:<[^()]*>\s*)?\(", regex::escape(&method.name));
    let (Some(list), Some(this)) = (cached_regex(&list), cached_regex(THIS_PARAMETER)) else {
        return false;
    };
    list.find(&source)
        .is_some_and(|open| this.is_match(&source[csharp_past_attributes(&source, open.end())..]))
}
