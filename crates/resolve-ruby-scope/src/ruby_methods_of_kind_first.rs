//! `ruby_methods_of_kind_first`: Ruby methods with the ones of a kind first.

use std::borrow::Borrow;

use crate::ruby_method_kind::RubyMethodKind;
use shared_model::{Language, Node};

/// `methods` with the Ruby ones of `kind` first, each part in its own order (fork `rubyMethodsOfKindFirst`,
/// `name-matcher.ts:31121-31134`): a pick of the first then takes one of the kind wherever there is one, and still the
/// first otherwise. With no `kind`, `methods` as they are. Methods of other languages never fit a kind.
pub fn ruby_methods_of_kind_first<T: Borrow<Node>>(methods: Vec<T>, kind: Option<RubyMethodKind>) -> Vec<T> {
    let Some(kind) = kind else { return methods };
    let fits = |m: &T| {
        let m = m.borrow();
        m.language == Language::Ruby && (m.is_static == Some(true)) == (kind == RubyMethodKind::Class)
    };
    let (first, rest): (Vec<T>, Vec<T>) = methods.into_iter().partition(fits);
    first.into_iter().chain(rest).collect()
}
