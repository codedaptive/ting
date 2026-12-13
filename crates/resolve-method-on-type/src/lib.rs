//! Method on type for reference resolution.

mod methods_of;
mod resolve_method_on_pinned_type;
mod resolve_method_on_type;
/// The supertype cache and the language rules that apply to this receiver.
#[derive(Clone, Copy)]
pub struct TypeSearch<'a> {
    pub memo: &'a resolve_type_memo::SwiftMemo,
    pub resolver: Option<&'a dyn resolve_language_api::LanguageResolver>,
}
mod supertype_names;

pub use methods_of::methods_of;
pub use resolve_method_on_pinned_type::resolve_method_on_pinned_type;
pub use resolve_method_on_type::resolve_method_on_type;
pub use supertype_names::supertype_names;
mod constructs_via_bare_call;
mod lookup_callee_return_type;
mod match_dotted_call_chain;
mod match_go_dotted_call_chain;
mod match_scoped_call_chain;
pub use match_scoped_call_chain::match_scoped_call_chain;
mod split_chain_call;
mod match_chain;
pub use match_chain::match_chain;
