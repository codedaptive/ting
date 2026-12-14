//! `value_loader`: the module a value's initializer hands a lazy loader (4fdda779 frameworks/react.ts:734-757).

use std::sync::LazyLock;

use ::resolve_base_model::context::ResolutionContext;
use ::shared::Node;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};
use regex::Regex;

use resolve_react_bindings::declaration_text;
use resolve_react_bindings::function_parts;
use resolve_react_bindings::initializer_at;
use resolve_react_bindings::js_regex;
use resolve_react_scopes::Scopes;
use crate::loaded_page::loaded_page;
use crate::loaded_page_type::LoadedPage;
use crate::loader_of::loader_of;
use resolve_react_scopes::loader_value;

static FIRST_IMPORT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r#"\bimport\s*\(\s*["']([^"']+)["']\s*\)"#));

/// The module the declaration's initializer loads lazily and the export its loader picks (`default` unless it picks
/// one): `lazy(() => import('./x'))`, wrapped or not, `dynamic(async () => (await import('./x')).default)`,
/// `.then((m) => ({ default: m.Chart }))`, in either branch of a conditional. A loader this does not read loads the
/// module its expression body's first import names; a block-bodied one that does not read loads none. `None` for a
/// value that loads nothing.
pub fn value_loader(declaration: &Node, ctx: &dyn ResolutionContext) -> Option<LoadedPage> {
    let code =
        strip_comments_for_regex(&declaration_text(declaration, ctx), CommentLang::TypeScript);
    let init = initializer_at(&code, declaration.name.len())?;
    let loader = loader_of(&code[init..])?;
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    let value = loader_value(&loader, root, None, &mut scopes);
    if let Some(page) = loaded_page(value, &mut scopes) {
        return Some(page);
    }
    let parts = function_parts(&loader).filter(|parts| !parts.block)?;
    let spec = FIRST_IMPORT.as_ref().ok()?.captures(parts.body)?;
    Some(LoadedPage {
        spec: spec[1].to_string(),
        member: "default".to_string(),
    })
}
